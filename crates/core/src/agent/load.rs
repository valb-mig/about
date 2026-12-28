const HIGH: u64 = 80;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Load {
    pub used: u64,
    pub size: u64,
    pub full: bool,
}

impl Load {
    pub fn share(&self) -> Option<u64> {
        if self.full {
            return Some(100);
        }
        let share = (self.used * 100).checked_div(self.size)?;
        (self.used > 0).then_some(share.min(100))
    }

    pub fn high(&self) -> bool {
        self.share().is_some_and(|share| share >= HIGH)
    }

    pub fn spend(&mut self, used: u64) {
        self.used = used;
        self.full = false;
    }
}
