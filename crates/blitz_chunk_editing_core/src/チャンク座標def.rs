//! チャンク編集の道具のコアが持つチャンク座標。エンジンの `チャンク座標` は blitz_engine にあり、blitz_engine は blitz_render に依存するため、
//! この層は自分の型で持つ。エンジンの型との変換は、層5の画面か層6の1か所で行う(`_doc/設計/ネイティブ版エディター基盤.md`「判断17」の依存の制約)。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, 大域メートル, 大域ワールド位置};

/// チャンク座標とは、大域世界の格子上で1チャンクを指す、東西の番号と南北の番号の組のことである。東と南へ増え、負の番号も取る。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct チャンク座標 {
    東西の番号: i32,
    南北の番号: i32,
}

impl M不変Data for チャンク座標 {}
impl MValueObject for チャンク座標 {}

/// 南北の番号を先に、東西の番号を後に比べる順。世界の区画割りがチャンクを並べる順(南北を外側、東西を内側)と同じであり、世界の木の区切りの鍵を表で並べるのに使う。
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
    /// 東西の番号も南北の番号も0のチャンク座標。
    pub const fn 原点() -> Self {
        Self { 東西の番号: 0, 南北の番号: 0 }
    }

    /// 東西の番号だけを置き換えたチャンク座標。
    #[must_use]
    pub const fn with東西の番号(self, 東西の番号: i32) -> Self {
        Self { 東西の番号, ..self }
    }

    /// 南北の番号だけを置き換えたチャンク座標。
    #[must_use]
    pub const fn with南北の番号(self, 南北の番号: i32) -> Self {
        Self { 南北の番号, ..self }
    }

    /// 東西の番号。東へ増える。
    pub fn 東西の番号(&self) -> i32 {
        self.東西の番号
    }

    /// 南北の番号。南へ増える。
    pub fn 南北の番号(&self) -> i32 {
        self.南北の番号
    }

    /// 一辺のチャンクの北西の角の大域ワールド位置。x が東、z が南であり、高さ(y)は0である。
    /// チャンクの座標から北西の角を計算する処理はこの1か所に置く。`blitz_engine` の `チャンク座標::calc大域原点` と同じ答えを返す約束であり、このクレートの値は回帰テスト `crates/blitz_chunk_editing_core/src/テストツール/法則/座標の向きと位置.rs` が固定し、エンジンとの一致は `crates/blitz_chunk_editing_view/src/テストツール/契約/チャンクの北西の角.rs` が確認する。
    pub fn calc北西の角の大域ワールド位置(&self, 一辺: メートル) -> 大域ワールド位置 {
        let 一辺 = 大域メートル::fromメートル(一辺);
        大域ワールド位置::new(一辺 * f64::from(self.東西の番号), 大域メートル::new(0.0), 一辺 * f64::from(self.南北の番号))
    }
}
