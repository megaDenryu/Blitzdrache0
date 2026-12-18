//! @explain @external @contract @purpose @see 建物の配置: チャンクに置いた建物1件。どの外形定義の建物を、どこに、どの向きで、どの基礎の半径で置いたかを持つ。
//! 向きは、上から見て建物のローカル座標を回す角であり、three.js の `rotation.y` と同じ向き(東を北へ回す向きが正)である。置くと0であり、回すコマンドとTransformを置き換えるコマンドが変える。
//! 画面に出す名前は、一覧とインスペクターに出す表示用の文字列であり、物の同一性にも探す手がかりにも使わない。
//! 建物の配置の同一性は建物の識別子で決まる。動かした後の配置も、同じ識別子なら同じ建物である(取り消しの材料は識別子で動かす前の配置を探す)。そのため `MEntity` であり、値の等しさ(`PartialEq`)は保存の形の往復のテストと取り消しの比較のためだけに持つ。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「建物の約束」の規則2・3・8。

use blitz_design::{MEntity, M不変Data, M不変Entity};
use blitz_math::{メートル, ラジアン};

use crate::{
    チャンクの格子点の範囲, 大きさなし, 建物の位置, 建物の基礎の半径, 建物の確認Error, 建物の識別子, 建物外形定義, 建物定義の識別子, 画面に出す名前, 縦の軸まわりの回転, 配置情報のTransform
};

/// @explain 建物の配置とは、建物の識別子と、建物定義の識別子と、建物の位置と、有限の向きと、建物の基礎の半径と、画面に出す名前の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub struct 建物の配置 {
    識別子: 建物の識別子,
    定義: 建物定義の識別子,
    位置: 建物の位置,
    向き: ラジアン,
    基礎: 建物の基礎の半径,
    名前: 画面に出す名前,
}

impl M不変Data for 建物の配置 {}
impl M不変Entity for 建物の配置 {}

impl MEntity for 建物の配置 {
    type 識別子 = 建物の識別子;

    fn 識別子(&self) -> &建物の識別子 {
        &self.識別子
    }
}

impl 建物の配置 {
    /// @explain 向きが有限であることを検査して作る。保存の形から読むときに使う。
    pub fn try_new(識別子: 建物の識別子, 定義: 建物定義の識別子, 位置: 建物の位置, 向き: ラジアン, 基礎: 建物の基礎の半径, 名前: 画面に出す名前) -> Result<Self, 建物の確認Error> {
        if !向き.値().is_finite() {
            return Err(建物の確認Error::向きが有限でない);
        }
        Ok(Self {
            識別子, 定義, 位置, 向き, 基礎, 名前
        })
    }

    /// @explain @see 置くときの配置。向きは0、基礎半径は定義の外接箱から求め、なじみ半径はその2倍である(操作の契約3)。
    pub fn try_定義の既定で置く(識別子: 建物の識別子, 名前: 画面に出す名前, 定義: &建物外形定義, 位置: 建物の位置) -> Result<Self, 建物の確認Error> {
        let 基礎 = 建物の基礎の半径::try_from基礎半径(定義.外接箱().calc基礎半径())?;
        Self::try_new(識別子, 定義.識別子(), 位置, ラジアン::new(0.0), 基礎, 名前)
    }

    pub fn 識別子(&self) -> &建物の識別子 {
        &self.識別子
    }

    pub fn 定義(&self) -> 建物定義の識別子 {
        self.定義
    }

    pub fn 位置(&self) -> 建物の位置 {
        self.位置
    }

    pub fn 向き(&self) -> ラジアン {
        self.向き
    }

    pub fn 基礎(&self) -> 建物の基礎の半径 {
        self.基礎
    }

    pub fn 名前(&self) -> &画面に出す名前 {
        &self.名前
    }

    // @explain @contract 範囲のチャンクに置いた配置の、世界の中の位置と向きを持つTransform。大きさは持たない。前提: 範囲は配置を置いたチャンクの範囲である。外へは、範囲と組にした `建物の配置情報` を通して答える。
    pub(crate) fn transform(&self, 範囲: &チャンクの格子点の範囲) -> 配置情報のTransform<縦の軸まわりの回転, 大きさなし> {
        let 回転 = 縦の軸まわりの回転::try_new(self.向き).unwrap_or_else(|エラー| panic!("建物の向きが有限であるという不変条件が破られた: {エラー}"));
        配置情報のTransform::new(self.位置.to大域ワールド位置(範囲), 回転, 大きさなし)
    }

    /// @explain @proof 外接箱を向きで回したときの、真上から見た東西の幅。外接箱の東西の長さ w と南北の長さ d から、w|cos| + d|sin| で求める。複製を元の隣へずらす長さに使う。
    pub fn 東西の幅(&self) -> メートル {
        let 箱 = 建物外形定義::識別子の定義を返す(self.定義).外接箱();
        let 東西 = 箱.最大の角().x() - 箱.最小の角().x();
        let 南北 = 箱.最大の角().z() - 箱.最小の角().z();
        東西 * self.向き.値().cos().abs() + 南北 * self.向き.値().sin().abs()
    }

    // @explain with位置。
    pub(crate) fn with位置(self, 位置: 建物の位置) -> Self {
        Self { 位置, ..self }
    }

    // @explain @contract with向き。前提: 向きは有限である(コマンドの検査が確認する)。
    pub(crate) fn with向き(self, 向き: ラジアン) -> Self {
        Self { 向き, ..self }
    }

    // @explain 画面に出す名前を置き換えた配置。
    pub(crate) fn with名前(self, 名前: 画面に出す名前) -> Self {
        Self { 名前, ..self }
    }

    // @explain 基礎の半径を置き換えた配置。
    pub(crate) fn with基礎(self, 基礎: 建物の基礎の半径) -> Self {
        Self { 基礎, ..self }
    }
}
