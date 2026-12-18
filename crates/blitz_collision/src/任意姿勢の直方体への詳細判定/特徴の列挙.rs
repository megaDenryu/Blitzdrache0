//! @purpose @contract 直方体の面6つ・辺12本・頂点8つを数え上げる並び。掃引の求解が候補を数える順をここが1箇所で決める。
//!
//! 並びを固定するのは、接触の時刻が並んだときにどの特徴の答えを返すかまで入力だけで決まるようにするためである。
//! 順は軸の並び(x・y・z)を外側、面の向きの並び(正・負)を内側に置く。辺は沿う軸を外側、次の軸の側・
//! そのさらに次の軸の側の順で内側に置く。頂点はx軸・y軸・z軸の側の順である。

use crate::shape::{直方体の面の向き, 直方体自身の座標軸};

use super::feature::{直方体の辺, 直方体の面, 直方体の頂点};

impl 直方体の面 {
    /// @explain 6つの面を、求解が候補を数える順に並べる。
    pub fn iter全部() -> impl Iterator<Item = Self> {
        直方体自身の座標軸::全部().into_iter().flat_map(|軸| 直方体の面の向き::全部().into_iter().map(move |側| Self::new(軸, 側)))
    }
}

impl 直方体の辺 {
    /// @explain 12本の辺を、求解が候補を数える順に並べる。
    pub fn iter全部() -> impl Iterator<Item = Self> {
        直方体自身の座標軸::全部().into_iter().flat_map(|沿う軸| {
            直方体の面の向き::全部()
                .into_iter()
                .flat_map(move |次の軸の側| 直方体の面の向き::全部().into_iter().map(move |次の次の軸の側| Self::new(沿う軸, 次の軸の側, 次の次の軸の側)))
        })
    }
}

impl 直方体の頂点 {
    /// @explain 8つの頂点を、求解が候補を数える順に並べる。
    pub fn iter全部() -> impl Iterator<Item = Self> {
        直方体の面の向き::全部().into_iter().flat_map(|x軸の側| {
            直方体の面の向き::全部()
                .into_iter()
                .flat_map(move |y軸の側| 直方体の面の向き::全部().into_iter().map(move |z軸の側| Self::from軸の並びの順の側([x軸の側, y軸の側, z軸の側])))
        })
    }
}
