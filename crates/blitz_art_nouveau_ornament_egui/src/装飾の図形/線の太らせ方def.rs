//! 線の太らせ方。

use std::f64::consts::TAU;

use blitz_art_nouveau_ornament::幾何::{ずれ, 点, 角};
use blitz_art_nouveau_ornament::描く操作の列::{変換の行列, 線の端, 線の継ぎ目, 線を引く操作};
use blitz_design::{MValueObject, M不変Data};

use super::{ずれの計算, 作りかけの輪郭, 平らにした部分経路, 画素の倍率, 線の側, 線の半幅};

// 線の太らせ方とは、線を引く操作の部分経路を、塗る領域の輪郭(閉じた折れ線)へ太らせるための値の組のことである。
// 太らせるのは線を引いた時点の行列の局所の座標であり(Canvas と同じ)、egui の点の座標の折れ線を局所の座標へ戻してから、線の半幅だけずらした縁と継ぎ目と端で囲む。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 線の太らせ方 {
    半幅: 線の半幅,
    画面から局所へ: 変換の行列,
    端: 線の端,
    継ぎ目: 線の継ぎ目,
}

impl M不変Data for 線の太らせ方 {}
impl MValueObject for 線の太らせ方 {}

// 局所の座標で、これより近い続きの点は同じ点とみなす。向きが丸めの差で暴れないようにする。
const 同じ点とみなす距離: f64 = 1e-9;

impl 線の太らせ方 {
    // 線を引く操作から作る。線を引いた時点の行列と外の行列を合わせた行列に逆が無ければ、局所の座標へ戻せないので None を返す。
    pub(super) fn from線を引く操作(操作: &線を引く操作, 外の行列: &変換の行列, 画素の倍率: &画素の倍率) -> Option<Self> {
        let 半幅 = 線の半幅::from線を引く操作(操作, 外の行列, 画素の倍率);
        let 画面から局所へ = 半幅.局所から画面へ().calc逆行列()?;
        Some(Self {
            半幅,
            画面から局所へ,
            端: 操作.線の端(),
            継ぎ目: 操作.線の継ぎ目(),
        })
    }

    pub(super) const fn 半幅(&self) -> &線の半幅 {
        &self.半幅
    }

    pub(super) const fn 継ぎ目(&self) -> 線の継ぎ目 {
        self.継ぎ目
    }

    // 平らにした部分経路の線を太らせた輪郭(egui の点の座標)。開いた線は1つ、閉じた線は外と内の2つの輪郭になる。点が1つだけの線は、端が丸なら円になり、平らなら何も描かない。
    pub(super) fn calc輪郭List(&self, 平らにした: &平らにした部分経路) -> Vec<Vec<点>> {
        let 点List = self.calc局所の点List(平らにした);
        match (点List.as_slice(), 平らにした.閉じているか()) {
            ([], _) => Vec::new(),
            ([点], _) if self.端 == 線の端::丸 => vec![self.calc円の輪郭(*点)],
            ([_], _) => Vec::new(),
            (_, false) => vec![self.calc開いた線の輪郭(&点List)],
            (_, true) => self.calc閉じた線の輪郭List(&点List),
        }
    }

    // 画面の点を局所の座標へ戻し、続けて同じ点をまとめる。閉じた線では、最初の点と同じ最後の点も除く。
    fn calc局所の点List(&self, 平らにした: &平らにした部分経路) -> Vec<点> {
        let mut 点List: Vec<点> = Vec::with_capacity(平らにした.点List().len());
        for 画面の点 in 平らにした.点List() {
            let 局所の点 = self.画面から局所へ.calc写した点(*画面の点);
            if 点List.last().is_none_or(|前の点| (局所の点 - *前の点).calc長さ() > 同じ点とみなす距離) {
                点List.push(局所の点);
            }
        }
        if 平らにした.閉じているか() && 点List.len() > 1 && 点List.first().zip(点List.last()).is_some_and(|(最初, 最後)| (*最後 - *最初).calc長さ() <= 同じ点とみなす距離) {
            点List.pop();
        }
        点List
    }

    // 開いた線の輪郭。片側を前へ、終わりの端を回って、反対の側を後ろへ、始めの端を回って閉じる。
    fn calc開いた線の輪郭(&self, 点List: &[点]) -> Vec<点> {
        let 向きList = calc向きList(点List.windows(2).map(|隣り合う点| (隣り合う点[0], 隣り合う点[1])));
        let mut 輪郭 = 作りかけの輪郭::from太らせ方(self);
        let mut 反対の側 = 作りかけの輪郭::from太らせ方(self);
        輪郭.片側を足す(点List, &向きList, 線の側::直角に回した側);
        反対の側.片側を足す(点List, &向きList, 線の側::直角に回した側の反対);
        if let (Some((最初の点, 最後の点)), Some((最初の向き, 最後の向き))) = (点List.first().zip(点List.last()), 向きList.first().zip(向きList.last())) {
            輪郭.端を足す(self.端, *最後の点, 最後の向き.calc直角に回したずれ());
            輪郭.逆順に足す(反対の側);
            輪郭.端を足す(self.端, *最初の点, 最初の向き.calc直角に回したずれ() * -1.0);
        }
        輪郭.into点List()
    }

    // 閉じた線の輪郭。片側を前へ1周した輪郭と、反対の側を後ろへ1周した輪郭の2つ。どちらも線の太った所を同じ向きに回るので、間の穴は巻き数が0になる。
    fn calc閉じた線の輪郭List(&self, 点List: &[点]) -> Vec<Vec<点>> {
        let 向きList = calc向きList(点List.iter().zip(点List.iter().cycle().skip(1)).map(|(始め, 終わり)| (*始め, *終わり)));
        let mut 輪郭 = 作りかけの輪郭::from太らせ方(self);
        let mut 反対の側 = 作りかけの輪郭::from太らせ方(self);
        輪郭.片側を足す(点List, &向きList, 線の側::直角に回した側);
        反対の側.片側を足す(点List, &向きList, 線の側::直角に回した側の反対);
        let mut 反対の側の輪郭 = 反対の側.into点List();
        反対の側の輪郭.reverse();
        vec![輪郭.into点List(), 反対の側の輪郭]
    }

    // 点が1つだけの線を丸い端で描いた円。
    fn calc円の輪郭(&self, 中心: 点) -> Vec<点> {
        let mut 輪郭 = 作りかけの輪郭::from太らせ方(self);
        輪郭.点を足す(中心 + self.半幅.calc輪郭までのずれ(ずれ::new(1.0, 0.0)));
        輪郭.弧を足す(中心, 角::fromラジアン(0.0), 角::fromラジアン(TAU));
        輪郭.into点List()
    }
}

// 線分ごとの、長さ1の向き。
fn calc向きList(線分List: impl Iterator<Item = (点, 点)>) -> Vec<ずれ> {
    線分List.map(|(始め, 終わり)| (終わり - 始め) * (1.0 / (終わり - 始め).calc長さ())).collect()
}
