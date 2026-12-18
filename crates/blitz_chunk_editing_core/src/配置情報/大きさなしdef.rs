//! @proof @contract 大きさなし: いつも1倍であり、大きさを変えられない配置情報の大きさ。建物が選ぶ。インスペクターに大きさの欄を出さない。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{インスペクターの欄, 欄の変更};

use crate::{軸ごとの大きさ, 配置情報の大きさ, 配置情報の既定の欄, 配置情報の欄の適用Error};

/// @proof 大きさなしとは、x・y・z のどの軸もいつも1倍である配置情報の大きさのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct 大きさなし;

impl M不変Data for 大きさなし {}
impl MValueObject for 大きさなし {}

impl 配置情報の大きさ for 大きさなし {
    fn to軸ごとの大きさ(&self) -> 軸ごとの大きさ {
        軸ごとの大きさ::default()
    }

    fn 欄list(&self) -> Vec<インスペクターの欄<配置情報の既定の欄>> {
        Vec::new()
    }

    fn try_apply欄の変更(&self, _変更: &欄の変更<配置情報の既定の欄>) -> Result<Self, 配置情報の欄の適用Error> {
        Err(配置情報の欄の適用Error::欄を持たない)
    }
}
