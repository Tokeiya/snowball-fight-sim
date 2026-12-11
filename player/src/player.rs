use anyhow::Result;

pub struct Player {
    id: u16,
    win: u32,
    loose: u32,
    param: u16,
}

impl Player {
    pub fn try_new(
        id: u16,
        health: u8,
        agility: u8,
        dodge: u8,
        accuracy: u8,
        power: u8,
    ) -> Result<Self> {
        todo!()
    }

    pub fn id(&self) -> u16 {
        todo!()
    }

    pub fn health(&self) -> u8 {
        todo!()
    }
    pub fn agility(&self) -> u8 {
        todo!()
    }

    pub fn dodge(&self) -> u8 {
        todo!()
    }

    pub fn accuracy(&self) -> u8 {
        todo!()
    }

    pub fn power(&self) -> u8 {
        todo!()
    }

    pub fn win(&self) -> u32 {
        todo!()
    }
}
