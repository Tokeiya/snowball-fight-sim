import csv
import sqlite3
from itertools import islice
from pathlib import Path
from typing import Iterator


def gen_iterate(path: Path) -> Iterator[list[str]]:
    with open(path) as file:
        reader = csv.reader(file, delimiter='\t')
        next(reader)

        for row in reader:
            yield row


def prepare(conn: sqlite3.Connection):
    conn.execute("""
                 CREATE TABLE players
                 (
                     id       INTEGER
                         PRIMARY KEY,
                     accuracy INTEGER NOT NULL,
                     agility  INTEGER NOT NULL,
                     dodge    INTEGER NOT NULL,
                     muscular INTEGER NOT NULL,
                     bulk     INTEGER NOT NULL
                 );
                 """)

    conn.execute("""
                 CREATE TABLE outcomes
                 (
                     left_id    INTEGER NOT NULL
                         REFERENCES players,
                     right_id   INTEGER NOT NULL
                         REFERENCES players,
                     left_wins  INTEGER NOT NULL,
                     right_wins INTEGER NOT NULL,
                     draws      INTEGER NOT NULL
                 );
                 """)

    conn.execute("""
                 CREATE VIEW players_outcomes AS
                 WITH left_bind AS (SELECT p.id, m.left_wins AS wins, m.draws, m.right_wins AS losses
                                    FROM players p
                                             INNER JOIN outcomes m ON p.id = m.left_id),
                      right_bind AS (SELECT p.id, m.right_wins AS wins, m.draws, m.left_wins AS losses
                                     FROM players p
                                              INNER JOIN outcomes m ON p.id = m.right_id),
                      union_bind AS (SELECT *
                                     FROM left_bind
                                     UNION ALL
                                     SELECT *
                                     FROM right_bind)
                 SELECT id,
                        CAST(SUM(wins) AS REAL) / SUM(wins + losses + draws) win_ratio,
                        SUM(wins) AS                                         wins,
                        SUM(draws)                                           draws,
                        SUM(losses)                                          losses
                 FROM union_bind
                 GROUP BY id;
                 """)

    conn.execute("""
                 CREATE VIEW merge_view AS
                 SELECT p.*, o.win_ratio, o.wins, o.draws, o.losses
                 FROM players p
                          INNER JOIN players_outcomes o ON p.id = o.id;
                 """)


def insert_players(conn: sqlite3.Connection, scr: Path):
    conn.executemany("INSERT INTO players(id, accuracy, agility, dodge, muscular, bulk) VALUES(?,?,?,?,?,?)",
                     [row[:-3] for row in gen_iterate(scr)])


def insert_outcomes(conn: sqlite3.Connection, scr: Path):
    conn.executemany("INSERT INTO outcomes(left_id, right_id, left_wins,right_wins, draws) VALUES(?,?,?,?,?)",
                     gen_iterate(scr))


def create_index(conn: sqlite3.Connection):
    conn.executescript("""
                       CREATE INDEX idx_players_accuracy
                           ON players (accuracy);

                       CREATE INDEX idx_players_agility
                           ON players (agility);

                       CREATE INDEX idx_players_bulk
                           ON players (bulk);

                       CREATE INDEX idx_players_muscular
                           ON players (muscular);
                       """)

    conn.executescript("""
                       CREATE INDEX idx_match_outcomes_draws
                           ON outcomes (draws);

                       CREATE INDEX idx_match_outcomes_left_id
                           ON outcomes (left_id);

                       CREATE INDEX idx_match_outcomes_left_wins
                           ON outcomes (left_wins);

                       CREATE INDEX idx_match_outcomes_right_id
                           ON outcomes (right_id);

                       CREATE INDEX idx_match_outcomes_right_wins
                           ON outcomes (right_wins);
                       """)


if __name__ == '__main__':
    with sqlite3.connect('ten_thousand.sqlite3', autocommit=True) as connection:
        connection.executescript("""
            PRAGMA journal_mode = OFF;
            PRAGMA synchronous = OFF;
            PRAGMA foreign_keys = OFF;
            PRAGMA cache_size = -1048576;
            PRAGMA temp_store = MEMORY;
            PRAGMA mmap_size = 2147483648;
            PRAGMA threads = 4;
        """)

        connection.autocommit = False

        print("prepare")
        prepare(connection)

        print("insert players")
        insert_players(connection, Path("./players_10000.tsv"))

        print("insert outcomes")
        insert_outcomes(connection, Path("./outcomes_10000.tsv"))

        print("create indexes")
        create_index(connection)

        connection.commit()

        connection.autocommit = True

        print("vacuum")
        connection.execute("VACUUM")
        print("analyze")
        connection.execute("ANALYZE")
