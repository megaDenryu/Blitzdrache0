//! @purpose @contract ボタンの説明: ツールバーのボタンと一覧の行に出す説明の文を、名前・詳細・ショートカットの表記・押せない理由の別々の値から組む。
//! 説明は必ず名前で始まる(記号だけのボタンは名前を画面に出さないため)。名前で始まっているかを文字列の前方一致で見ずに、組む側が部品を別々に持ち、組む工程の1か所で並べる。UI のカタログも同じ型で組み、製品の文の形を写さない。
//! 形は「名前: 詳細 (ショートカット)。理由」であり、詳細・ショートカット・理由は無いこともある。

use blitz_design::{MValueObject, M不変Data};

use crate::押せない理由の文;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ボタンの説明 {
    名前: String,
    詳細: Option<String>,
    ショートカットの表記: String, // 無いときは空
    押せない理由: Option<押せない理由の文>,
}

impl M不変Data for ボタンの説明 {}
impl MValueObject for ボタンの説明 {}

impl ボタンの説明 {
    pub fn from名前(名前: impl Into<String>) -> Self {
        Self {
            名前: 名前.into(),
            詳細: None,
            ショートカットの表記: String::new(),
            押せない理由: None,
        }
    }

    #[must_use]
    pub fn with詳細(self, 詳細: Option<String>) -> Self {
        Self { 詳細, ..self }
    }

    #[must_use]
    pub fn withショートカットの表記(self, ショートカットの表記: impl Into<String>) -> Self {
        Self {
            ショートカットの表記: ショートカットの表記.into(),
            ..self
        }
    }

    #[must_use]
    pub fn with押せない理由(self, 押せない理由: Option<押せない理由の文>) -> Self {
        Self { 押せない理由, ..self }
    }

    /// @explain 説明の文を組む。「名前」の後ろに、詳細があれば「: 詳細」、ショートカットがあれば「 (ショートカット)」、押せない理由があれば「。理由」を続ける。
    pub fn to文(&self) -> String {
        let mut 文 = self.名前.clone();
        if let Some(詳細) = &self.詳細 {
            文.push_str(&format!(": {詳細}"));
        }
        if !self.ショートカットの表記.is_empty() {
            文.push_str(&format!(" ({})", self.ショートカットの表記));
        }
        if let Some(理由) = &self.押せない理由 {
            文.push_str(&format!("。{}", 理由.表記()));
        }
        文
    }
}
