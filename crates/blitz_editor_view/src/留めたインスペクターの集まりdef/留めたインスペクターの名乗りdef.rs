//! 留めたインスペクターの名乗り: 留めたインスペクターが留める物の、種類の名前と画面に出す名前。タブの題名と、物が今の世界に無いときの文に使う。
//! 物がファイルから消えた後も題名を出せるよう、層6が物を留めたときと、物の名前が変わったときに控える。

use blitz_design::{MValueObject, M不変Data};

/// 留めたインスペクターの名乗りとは、留めたインスペクターが留める物の種類の名前(「建物」「動物」など)と、画面に出す名前の組のことである。同じ型の文字列が2つあるため、既定の値から `with〜` で1つずつ置き換えて作る。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct 留めたインスペクターの名乗り {
    種類の名前: String,
    画面に出す名前: String,
}

impl M不変Data for 留めたインスペクターの名乗り {}
impl MValueObject for 留めたインスペクターの名乗り {}

impl 留めたインスペクターの名乗り {
    /// 種類の名前を置き換えた値。
    #[must_use]
    pub fn with種類の名前(&self, 種類の名前: impl Into<String>) -> Self {
        Self {
            種類の名前: 種類の名前.into(),
            ..self.clone()
        }
    }

    /// 画面に出す名前を置き換えた値。
    #[must_use]
    pub fn with画面に出す名前(&self, 画面に出す名前: impl Into<String>) -> Self {
        Self {
            画面に出す名前: 画面に出す名前.into(),
            ..self.clone()
        }
    }

    /// 物の画面に出す名前。
    pub fn 画面に出す名前(&self) -> &str {
        &self.画面に出す名前
    }

    /// タブに出す題名。名前は重なりうるため、種類と名前を並べる(例「建物: 家 1」)。
    pub fn 題名(&self) -> String {
        format!("{}: {}", self.種類の名前, self.画面に出す名前)
    }
}
