//! @explain @purpose 通った実行が返す1文の組み立て。受け取るのは各判定の実測と絵の保存先、返すのは人が読む要約である。
//!
//! 段差の実測へ境界番号を添えるのは、どの境界の段差かを要約だけで読めるようにするためである。

use blitz_file::絶対ファイルパス;

use super::composition::継ぎ目を見る構図;
use super::judgment::{境界の両側の影画素数, 境界の段差};

pub(super) struct 検収の実測<'実測> {
    pub(super) 分け方: &'実測 str,
    pub(super) 四区分の成立: [usize; 4],
    pub(super) 境界の影: &'実測 [境界の両側の影画素数],
    pub(super) 段差: Vec<境界の段差>,
    pub(super) 本番の絵のパス: &'実測 絶対ファイルパス,
    pub(super) 可視化画像のパス: &'実測 絶対ファイルパス,
}

impl 検収の実測<'_> {
    pub(super) fn to検収の要約(&self, 構図: 継ぎ目を見る構図) -> String {
        let 境界の影の記述 = format!("[{}]", self.境界の影.iter().map(|境界| format!("({}, {})", 境界.手前側の影画素数, 境界.奥側の影画素数)).collect::<Vec<_>>().join(", "));
        let 成立の呼び名 = if 構図.影の画素で四区分の成立を見るか() { "影画素数" } else { "受光画素数" };
        format!(
            "構図は{}、{}、距離区分別の{成立の呼び名}{:?}、境界の両側の影画素数{}、{}、絵は{}と{}",
            構図.呼び名(),
            self.分け方,
            self.四区分の成立,
            境界の影の記述,
            self.段差の記述(),
            self.本番の絵のパス,
            self.可視化画像のパス
        )
    }

    fn 段差の記述(&self) -> String {
        let 記述: Vec<String> = self
            .段差
            .iter()
            .map(|測定| format!("境界{}は段差{:.3}(距離区分の内側の勾配{:.3}、{})", 測定.境界番号, 測定.段差, 測定.内側の勾配, 測定.内訳))
            .collect();
        if 記述.is_empty() {
            return "輝度段差を測れた境界は無い".to_string();
        }
        記述.join("・")
    }
}
