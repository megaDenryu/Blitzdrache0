//! @explain @purpose @coupled @see チャンク編集の道具のコアが持つチャンク座標。エンジンの `チャンク座標` は blitz_engine にあり、blitz_engine は blitz_render に依存するため、
//! この層は自分の型で持つ。エンジンの型との変換は、層5の画面か層6の1か所で行う(`_doc/設計/ネイティブ版エディター基盤.md`「判断17」の依存の制約)。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;
use blitz_math::{メートル, 大域メートル, 大域ワールド位置};

/// @explain チャンク座標とは、大域世界の格子上で1チャンクを指す、東西の番号と南北の番号の組のことである。東と南へ増え、負の番号も取る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct チャンク座標 {
    東西の番号: i32,
    南北の番号: i32,
}

impl M不変Data for チャンク座標 {}
impl MValueObject for チャンク座標 {}

/// @explain @purpose 南北の番号を先に、東西の番号を後に比べる順。世界の区画割りがチャンクを並べる順(南北を外側、東西を内側)と同じであり、シーン構造の区切りの鍵を表で並べるのに使う。
impl Ord for チャンク座標 {
    fn cmp(&self, 相手: &Self) -> std::cmp::Ordering {
        (self.南北の番号, self.東西の番号).cmp(&(相手.南北の番号, 相手.東西の番号))
    }
}

impl PartialOrd for チャンク座標 {
    fn partial_cmp(&self, 相手: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(相手))
    }
}

impl チャンク座標 {
    pub const fn 原点() -> Self {
        Self { 東西の番号: 0, 南北の番号: 0 }
    }

    #[must_use]
    pub const fn with東西の番号(self, 東西の番号: i32) -> Self {
        Self { 東西の番号, ..self }
    }

    #[must_use]
    pub const fn with南北の番号(self, 南北の番号: i32) -> Self {
        Self { 南北の番号, ..self }
    }

    /// @explain 東西の番号。東へ増える。
    pub fn 東西の番号(&self) -> i32 {
        self.東西の番号
    }

    /// @explain 南北の番号。南へ増える。
    pub fn 南北の番号(&self) -> i32 {
        self.南北の番号
    }

    /// @explain @contract 画面に出すチャンクの名前「チャンク(東 <東西の番号>・南 <南北の番号>)」。方角の語は `座標軸` から取る。チャンクの名前を画面に出す所は、この1か所を呼ぶ。
    pub fn to画面の名前(&self) -> String {
        format!("チャンク({} {}・{} {})", 座標軸::X.方角の語(), self.東西の番号, 座標軸::Z.方角の語(), self.南北の番号)
    }

    /// @explain チャンクを格子で選ぶ欄の見出し「シーンのチャンク(東 x・南 z)」。2つの番号の向きを、方角の語と軸の字で言う。
    pub fn 格子の見出し() -> String {
        format!("シーンのチャンク({} {}・{} {})", 座標軸::X.方角の語(), 座標軸::X.表記(), 座標軸::Z.方角の語(), 座標軸::Z.表記())
    }

    /// @explain @contract @coupled 一辺のチャンクの北西の角の大域ワールド位置。x が東、z が南であり、高さ(y)は0である。
    /// チャンクの座標から北西の角を計算する処理はこの1か所に置く。`blitz_engine` の `チャンク座標::calc大域原点` と同じ答えを返す約束であり、このクレートの値は回帰テスト `crates/blitz_chunk_editing_core/src/テストツール/法則/座標の向きと位置.rs` が固定し、エンジンとの一致は `crates/blitz_chunk_editing_view/src/テストツール/契約/チャンクの北西の角.rs` が確認する。
    pub fn calc北西の角の大域ワールド位置(&self, 一辺: メートル) -> 大域ワールド位置 {
        let 一辺 = 大域メートル::fromメートル(一辺);
        大域ワールド位置::new(一辺 * f64::from(self.東西の番号), 大域メートル::new(0.0), 一辺 * f64::from(self.南北の番号))
    }
}
