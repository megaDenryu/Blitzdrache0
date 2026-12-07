//! 色の止まりの並び。

use blitz_design::{MValueObject, M不変Data};

use super::{色, 色の止まり};

/// 色の止まりListとは、1つのグラデーションの色の止まりを、位置の昇順に並べたもののことである。同じ位置の止まりは足した順に並ぶ(Canvas と同じ)。
/// 止まりが1つも無いグラデーションは、Canvas と同じく透明な黒で塗る。そう解釈するのは egui の図形の層である。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 色の止まりList {
    止まりlist: Vec<色の止まり>,
}

impl M不変Data for 色の止まりList {}
impl MValueObject for 色の止まりList {}

impl 色の止まりList {
    /// 色の止まりを1つ足した並び。Canvas の `addColorStop(位置, 色)` に当たる。
    /// 注意: 位置は0〜1の有限の数でなければならない。Canvas はそれ以外を例外にする。位置はコードに書いた定数なので、外れたら書き手の誤りとして止める。
    #[must_use]
    pub fn with色の止まり(&self, 位置: f64, 色: 色) -> Self {
        assert!((0.0..=1.0).contains(&位置), "色の止まりの位置{位置}が0〜1の範囲に無い");
        let 足す所 = self.止まりlist.partition_point(|止まり| 止まり.位置() <= 位置);
        let mut 止まりlist = self.止まりlist.clone();
        止まりlist.insert(足す所, 色の止まり::from位置と色(位置, 色));
        Self { 止まりlist }
    }

    /// 位置の昇順に並んだ色の止まり。
    pub fn 止まりlist(&self) -> &[色の止まり] {
        &self.止まりlist
    }
}
