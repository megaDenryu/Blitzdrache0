//! @purpose @contract 板を識別する名前を所有し、文字列として読む場所をUIとの境界へ限る。

/// @explain 描画ごとに同じ板を識別するために、所有する文字列を包む名前。
#[derive(Debug, Clone, PartialEq, Eq)]
#[repr(transparent)]
pub struct ゲーム画面の板の名前(String);

impl blitz_design::M不変Data for ゲーム画面の板の名前 {}
impl blitz_design::MValueObject for ゲーム画面の板の名前 {}

impl ゲーム画面の板の名前 {
    pub fn from文字列(名前: String) -> Self {
        Self(名前)
    }

    /// @explain 外部のUIで識別子を作るために、名前の文字列を借りる。
    pub fn as文字列(&self) -> &str {
        &self.0
    }
}
