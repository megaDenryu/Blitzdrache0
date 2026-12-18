//! @explain 配色点List。

use blitz_design::{MValueObject, M不変Data};

use super::{色, 配色点};

/// @explain @external 配色点Listとは、1つのグラデーションの配色点を、位置の昇順に並べたもののことである。同じ位置の配色点は足した順に並ぶ(Canvas と同じ)。
/// 配色点が1つも無いグラデーションは、Canvas と同じく透明な黒で塗る。そう解釈するのは egui の図形の層である。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 配色点List {
    配色点list: Vec<配色点>,
}

impl M不変Data for 配色点List {}
impl MValueObject for 配色点List {}

impl 配色点List {
    /// @explain @contract @external 配色点を1つ足した配色点List。Canvas の `addColorStop(位置, 色)` に当たる。
    /// 注意: 位置は0〜1の有限の数でなければならない。Canvas はそれ以外を例外にする。位置はコードに書いた定数なので、外れたら書き手の誤りとして止める。
    #[must_use]
    pub fn with配色点(&self, 位置: f64, 色: 色) -> Self {
        assert!((0.0..=1.0).contains(&位置), "配色点の位置{位置}が0〜1の範囲に無い");
        let 足す所 = self.配色点list.partition_point(|配色点| 配色点.位置() <= 位置);
        let mut 配色点list = self.配色点list.clone();
        配色点list.insert(足す所, 配色点::from位置と色(位置, 色));
        Self { 配色点list }
    }

    /// @explain 位置の昇順に並んだ配色点。
    pub fn 配色点list(&self) -> &[配色点] {
        &self.配色点list
    }
}
