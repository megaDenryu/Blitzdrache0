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
    /// チャンクの座標から北西の角を計算する処理はこの1か所に置く。`blitz_engine` の `チャンク座標::calc大域原点` と同じ答えになることを、両方に依存する層5の画面の試験が確かめる。
    pub fn calc北西の角の大域ワールド位置(&self, 一辺: メートル) -> 大域ワールド位置 {
        let 一辺 = 大域メートル::fromメートル(一辺);
        大域ワールド位置::new(一辺 * f64::from(self.東西の番号), 大域メートル::new(0.0), 一辺 * f64::from(self.南北の番号))
    }
}

// 注意: この試験は `チャンク座標` を `use` で取り込まず `super::` の経路で名指す。同じ名前の型が blitz_engine と editor_server にもあり、`cargo xtask conform` の型の分量の計測は、このファイルの `use` が型名を持ち込むと、このファイルの impl をこのファイルの定義へ引き当てられなくなるためである。
#[cfg(test)]
mod tests {
    use blitz_math::{メートル, 大域メートル, 大域ワールド位置};

    #[test]
    fn チャンクの北西の角は東西の番号を東へ南北の番号を南へ一辺ずつ並べた位置である() {
        let 座標 = super::チャンク座標::原点().with東西の番号(2).with南北の番号(-1);
        let 期待 = 大域ワールド位置::new(大域メートル::new(512.0), 大域メートル::new(0.0), 大域メートル::new(-256.0));
        assert_eq!(座標.calc北西の角の大域ワールド位置(メートル::new(256.0)), 期待);
    }
}
