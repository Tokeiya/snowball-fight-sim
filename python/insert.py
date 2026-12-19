from typing import Iterator
import psycopg as pg
from psycopg import sql
from pathlib import Path
import csv


def gen_iterate(path: Path) -> Iterator[list[str]]:
    with open(path) as file:
        reader = csv.reader(file, delimiter='\t')
        next(reader)

        for row in reader:
            yield row


def prepare_table(conn: pg.Connection, shema: str):
    conn.execute(
        sql.SQL("CREATE SCHEMA {}").format(sql.Identifier(shema))
    )
    conn.execute(
        sql.SQL("SET SEARCH_PATH TO {}").format(sql.Identifier(shema)),
    )

    conn.execute("""
                 CREATE TABLE players
                 (
                     id       INTEGER NOT NULL
                         PRIMARY KEY,
                     accuracy INTEGER NOT NULL,
                     agility  INTEGER NOT NULL,
                     dodge    INTEGER NOT NULL,
                     muscular INTEGER NOT NULL,
                     bulk     INTEGER NOT NULL
                 );
                 """
                 )

    conn.execute("""
                 CREATE TABLE outcomes
                 (
                     left_id    INTEGER NOT NULL
                         CONSTRAINT outcomes_players_id_fk
                             REFERENCES players,
                     right_id   INTEGER NOT NULL
                         CONSTRAINT outcomes_players_id_fk_2
                             REFERENCES players,
                     left_wins  INTEGER NOT NULL,
                     right_wins INTEGER NOT NULL,
                     draws      INTEGER NOT NULL
                 );
                 """)


def copy_data(conn: pg.Connection, players: Path, outcomes: Path):
    print("insert players")
    with conn.cursor() as cur:
        with cur.copy("COPY players FROM STDIN ") as cp:
            for elem in gen_iterate(players):
                cp.write_row(elem[:-3])

    print("insert outcomes")
    with conn.cursor() as cur:
        with cur.copy("COPY outcomes FROM STDIN ") as cp:
            for elem in gen_iterate(outcomes):
                cp.write_row(elem)


def create_index(conn: pg.Connection):
    print("idx_players_accuracy creating")
    conn.execute("""
                 CREATE INDEX idx_players_accuracy ON players (accuracy)
                 """)

    print("idx_players_agility creating")
    conn.execute("""
                 CREATE INDEX idx_players_agility ON players (agility)
                 """)

    print("idx_players_dodge creating")
    conn.execute("""
                 CREATE INDEX idx_players_dodge ON players (dodge)
                 """)

    print("idx_players_muscular creating")
    conn.execute("""
                 CREATE INDEX idx_players_muscular ON players (muscular)
                 """)

    print("idx_players_bulk creating")
    conn.execute("""
                 CREATE INDEX idx_players_bulk ON players (bulk)
                 """)

    print("idx_outcomes_left_wins creating")
    conn.execute("""
                 CREATE INDEX idx_outcomes_left_wins ON outcomes (left_wins)
                 """)

    print("idx_outcomes_right_wins creating")
    conn.execute("""
                 CREATE INDEX idx_outcomes_right_wins ON outcomes (right_wins)
                 """)

    print("idx_outcomes_draws creating")
    conn.execute("""
                 CREATE INDEX idx_outcomes_draws ON outcomes (draws)
                 """)

    print("All indexes created")


def create_view(conn: pg.Connection):
    conn.execute("""
                 CREATE VIEW agg_outcomes(id, win_ratio, wins, draws, losses) AS
                 WITH left_bind AS (SELECT p.id,
                                           o.left_wins  AS wins,
                                           o.draws,
                                           o.right_wins AS losses
                                    FROM k.players p
                                             JOIN k.outcomes o ON p.id = o.left_id),
                      right_bind AS (SELECT p.id,
                                            o.right_wins AS wins,
                                            o.draws,
                                            o.left_wins  AS losses
                                     FROM k.players p
                                              JOIN k.outcomes o ON p.id = o.right_id),
                      union_agg AS (SELECT left_bind.id,
                                           left_bind.wins,
                                           left_bind.draws,
                                           left_bind.losses
                                    FROM left_bind
                                    UNION ALL
                                    SELECT right_bind.id,
                                           right_bind.wins,
                                           right_bind.draws,
                                           right_bind.losses
                                    FROM right_bind),
                      with_ratio AS (SELECT union_agg.id,
                                            SUM(union_agg.wins)::DOUBLE precision /
                                   SUM(union_agg.wins + union_agg.draws + union_agg.losses)::DOUBLE precision AS win_ratio, SUM(union_agg.wins) AS wins,
                                            SUM(union_agg.draws)  AS draws,
                                            SUM(union_agg.losses) AS losses
                                     FROM union_agg
                                     GROUP BY union_agg.id)
                 SELECT id,
                        win_ratio,
                        wins,
                        draws,
                        losses
                 FROM with_ratio;
                 """)

    conn.execute("""
                 CREATE
                 MATERIALIZED VIEW merged_view AS
                 SELECT p.id,
                        p.accuracy,
                        p.agility,
                        p.dodge,
                        p.muscular,
                        p.bulk,
                        a.win_ratio,
                        a.wins,
                        a.draws,
                        a.losses
                 FROM k.agg_outcomes a
                          JOIN k.players p ON a.id = p.id;

                 ALTER
                 MATERIALIZED VIEW merged_view OWNER TO tokeiya3;

                 CREATE UNIQUE INDEX idx_merged_view_id
                     ON merged_view (id);

                 CREATE INDEX idx_merged_view_accuracy
                     ON merged_view (accuracy);

                 CREATE INDEX idx_merged_view_agility
                     ON merged_view (agility);

                 CREATE INDEX idx_merged_view_dodge
                     ON merged_view (dodge);

                 CREATE INDEX idx_merged_view_muscular
                     ON merged_view (muscular);

                 CREATE INDEX idx_merged_view_bulk
                     ON merged_view (bulk);

                 CREATE INDEX idx_merged_view_win_ratio
                     ON merged_view (win_ratio);

                 CREATE INDEX idx_merged_view_wins
                     ON merged_view (wins);

                 CREATE INDEX idx_merged_view_draws
                     ON merged_view (draws);

                 CREATE INDEX idx_merged_view_losses
                     ON merged_view (losses);
                 """)


def import_data(schema: str, conn_str: str, players: Path, outcomes: Path):
    with pg.connect(conn_str) as conn:
        conn.autocommit = True

        with conn.transaction():
            conn.execute("""
                SET synchronous_commit = off;
                SET session_replication_role = 'replica';
                SET work_mem = '1GB';
                SET maintenance_work_mem = '2GB';
                SET temp_buffers = '2GB';
                SET max_parallel_workers_per_gather = 4;
                SET parallel_setup_cost = 0;
                SET parallel_tuple_cost = 0;
            """)

            print("prepare tables")
            prepare_table(conn, shema=schema)

            copy_data(conn, players, outcomes)
            create_index(conn)
            create_view(conn)


# Press the green button in the gutter to run the script.
if __name__ == '__main__':
    print(Path.cwd())
    import_data("k", "postgresql://blue:5432/snow_ball", Path('./data/players_1000.tsv'),
                Path("./data/outcomes_1000.tsv"))

    import_data("ten_k", "postgresql://blue:5432/snow_ball", Path('./data/players_10000.tsv'),
                Path("./data/outcomes_10000.tsv"))
