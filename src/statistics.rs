#[derive(Debug, Default)]
pub struct Statistics {
    pub blocked: u64,
    pub allowed: u64,
    pub forwarded: u64,
}

impl Statistics {
    pub fn record_blocked(&mut self) {
        self.blocked += 1;
    }

    pub fn record_allowed(&mut self) {
        self.allowed += 1;
    }

    pub fn record_forwarded(&mut self) {
        self.forwarded += 1;
    }

    pub fn total(&self) -> u64 {
        self.blocked + self.allowed + self.forwarded
    }
}
