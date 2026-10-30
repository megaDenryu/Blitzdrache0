#[derive(Clone, Copy)]
pub(crate) struct 通知するログの件数(u64);

impl 通知するログの件数 {
    pub(crate) fn from値(件数: u64) -> Self {
        Self(件数)
    }

    pub(crate) fn 値(self) -> u64 {
        self.0
    }

    pub(crate) fn 零か(self) -> bool {
        self.0 == 0
    }
}

impl std::fmt::Display for 通知するログの件数 {
    fn fmt(&self, 書き先: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(書き先, "{}", self.0)
    }
}
