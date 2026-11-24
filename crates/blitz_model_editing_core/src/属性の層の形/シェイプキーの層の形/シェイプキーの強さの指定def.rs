//! シェイプキーの変位に保存した強さを掛けるか、零として計算するか、指定した1つのシェイプキーだけを上限の強さで掛けるか。
use blitz_design::{MEntity, MValueObject, M不変Data};

use super::{シェイプキー, シェイプキーの強さ, シェイプキーの識別子};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum シェイプキーの強さの指定 {
    保存した強さ,
    零,
    指定したシェイプキーだけを上限にする(シェイプキーの識別子), // シェイプキーを編集するあいだ、動かした量と見える量を一致させるために使う。ほかのシェイプキーは零にする
}

impl M不変Data for シェイプキーの強さの指定 {}
impl MValueObject for シェイプキーの強さの指定 {}

impl シェイプキーの強さの指定 {
    pub(super) fn find掛ける強さ(self, 対象のシェイプキー: &シェイプキー) -> Option<シェイプキーの強さ> {
        match self {
            Self::保存した強さ => (!対象のシェイプキー.強さ().零か()).then_some(対象のシェイプキー.強さ()),
            Self::零 => None,
            Self::指定したシェイプキーだけを上限にする(識別子) => (*対象のシェイプキー.識別子() == 識別子).then_some(シェイプキーの強さ::上限()),
        }
    }
}
