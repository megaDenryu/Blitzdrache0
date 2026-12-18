//! @explain @purpose 選択肢のメニューの内容: 再生の操作の表示から読んだ、再生の選択肢のメニューに上から順に出ている選択肢の名前と、今選んでいる名前と、選択肢が無いときの理由。
//! この内容は、台本を書く AI と人が番号を知れるよう、起動したときに標準出力へ出す。台本の「再生の選択肢を選ぶ」の番号が、メニューのどの名前に当たるかを確認するためにも使う。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::{再生の操作の表示, 再生の選択肢の位置, 再生の選択肢の名前, 押せない理由の文};

use super::再生の選択肢の検索error::再生の選択肢の検索Error;

/// @explain 選択肢のメニューの内容とは、再生の選択肢のメニューに上から順に出ている選択肢の名前と、今選んでいる名前と、選択肢が1つも無いときに再生を押せない理由のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 選択肢のメニューの内容 {
    名前list: Vec<再生の選択肢の名前>, // メニューの上から順。一覧を読めなかったときは空
    選んでいる名前: Option<再生の選択肢の名前>,
    押せない理由: Option<押せない理由の文>, // 再生を押せない理由。選択肢が空のときに、空の理由として使う
}

impl M不変Data for 選択肢のメニューの内容 {}
impl MValueObject for 選択肢のメニューの内容 {}

impl 選択肢のメニューの内容 {
    pub(super) fn from再生の操作の表示(表示: &再生の操作の表示) -> Self {
        Self {
            名前list: 表示.選択肢の項目list().iter().map(|項目| 項目.名前().clone()).collect(),
            選んでいる名前: 表示.選んでいる名前().cloned(),
            押せない理由: 表示.押せない理由の文().cloned(),
        }
    }

    /// @explain @purpose 台本を書く者が番号を知るための、標準出力へ出す行。メニューの上から順に「番号と名前」を並べ、選んでいる名前を添える。選択肢が1つも無ければ、その理由を出す。
    pub(super) fn 報告の行list(&self) -> Vec<String> {
        if self.名前list.is_empty() {
            return vec![format!("再生の選択肢のメニューは空: {}", self.空の理由())];
        }
        let mut 行list = vec![format!("再生の選択肢のメニュー({}つ。番号は上から0始まり)", self.名前list.len())];
        行list.extend(self.名前list.iter().enumerate().map(|(番号, 名前)| format!("  {番号}番「{}」", 名前.表記())));
        行list.extend(self.選んでいる名前.iter().map(|名前| format!("  今選んでいる選択肢は「{}」", 名前.表記())));
        行list
    }

    /// @explain 番号の位置に出ている選択肢の名前。メニューの範囲の外か、メニューが空なら、その理由を返す。
    pub(super) fn try_find選択肢の名前(&self, 位置: 再生の選択肢の位置) -> Result<&再生の選択肢の名前, 再生の選択肢の検索Error> {
        let 番号 = 位置.番号();
        self.名前list.get(番号).ok_or_else(|| {
            if self.名前list.is_empty() {
                再生の選択肢の検索Error::メニューが空 { 番号, 理由: self.空の理由() }
            } else {
                再生の選択肢の検索Error::番号が範囲の外 {
                    番号, 選択肢の数: self.名前list.len()
                }
            }
        })
    }

    // @explain 選択肢が1つも無いときの理由の文。再生を押せない理由を持たなければ、理由を読めなかったと答える。
    fn 空の理由(&self) -> String {
        self.押せない理由.as_ref().map_or_else(|| "理由を読めなかった".to_string(), |理由| 理由.表記().to_string())
    }
}
