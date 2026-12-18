//! @explain 像の側の値が失われうる層Kind: 層を鏡像の層の下へ動かすとき、像の側に持つ値が元の側の値の鏡で置き換わることがある層の種類。

use blitz_design::{MValueObject, M不変Data};

use crate::{属性の層, 操作の層の中身};

/// @explain 像の側の値が失われうる層Kindとは、層を鏡像の層の下へ動かすとき、像の側に持つ値が元の側の値の鏡で置き換わって失われることがある層の種類(手動編集の層・シェイプキーの層・スキンの層・UV の層・材質の層)のことである。単独の操作の層は値を持たない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 像の側の値が失われうる層Kind {
    /// @explain 手動編集の層。失われる値は、元の形の頂点の移動である。
    手動編集,
    /// @explain シェイプキーの層。失われる値は、シェイプキーの頂点の変位である。
    シェイプキー,
    /// @explain スキンの層。失われる値は、頂点のスキンウェイトである。
    スキン,
    /// @explain UV の層。失われる値は、面の角の UV である。
    UV,
    /// @explain 材質の層。失われる値は、面の材質の割り当てである。
    材質,
}

impl M不変Data for 像の側の値が失われうる層Kind {}
impl MValueObject for 像の側の値が失われうる層Kind {}

impl 像の側の値が失われうる層Kind {
    // @explain 操作の層の中身から、像の側の値が失われうる層の種類を作る。単独の操作の層は値を持たないので None を返す。
    pub(crate) fn from操作の層の中身(中身: &操作の層の中身) -> Option<Self> {
        match 中身 {
            操作の層の中身::手動編集(_) => Some(Self::手動編集),
            操作の層の中身::UVの層(_) => Some(Self::UV),
            操作の層の中身::属性の層(属性の層::シェイプキー(_)) => Some(Self::シェイプキー),
            操作の層の中身::属性の層(属性の層::スキン(_)) => Some(Self::スキン),
            操作の層の中身::属性の層(属性の層::材質(_)) => Some(Self::材質),
            操作の層の中身::単独の操作(_) => None,
        }
    }

    /// @purpose 失われる値の名前(利用者に見せる文で使う)。
    pub fn 値の名前(self) -> &'static str {
        match self {
            Self::手動編集 => "頂点の移動",
            Self::シェイプキー => "シェイプキーの変位",
            Self::スキン => "スキンウェイト",
            Self::UV => "UV",
            Self::材質 => "材質の割り当て",
        }
    }

    /// @explain 失われる値の数の表記(例: 「12頂点」)。シェイプキーの層では、キーごとの頂点数の合計を数えるため、「延べ」を付ける(例: 「延べ30頂点」)。
    pub fn 数の表記(self, 個数: usize) -> String {
        match self {
            Self::シェイプキー => format!("延べ{個数}{}", self.数の単位()),
            Self::手動編集 | Self::スキン | Self::UV | Self::材質 => format!("{個数}{}", self.数の単位()),
        }
    }

    /// @explain 失われる値を数える単位(「頂点」「面の角」「面」)。
    pub fn 数の単位(self) -> &'static str {
        match self {
            Self::手動編集 | Self::シェイプキー | Self::スキン => "頂点",
            Self::UV => "面の角",
            Self::材質 => "面",
        }
    }
}
