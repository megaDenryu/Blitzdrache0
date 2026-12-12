//! 宣言の種類ごとに許す範囲。数は目録と同じ有限な値を持つ。
use blitz_game_catalog::{ゲームの物のtraitの不変の識別子, コンポーネントの欄の番号, コンポーネントの欄の角度, コンポーネントの欄の長さ};
use serde::{Deserialize, Serialize};
/// 数の下限と上限はそれぞれ省略できる。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum 公開パラメータの許す範囲 {
    /// 長さの下限と上限。
    長さ(Option<コンポーネントの欄の長さ>, Option<コンポーネントの欄の長さ>),
    /// 角度の下限と上限。
    角度(Option<コンポーネントの欄の角度>, Option<コンポーネントの欄の角度>),
    /// 番号の下限と上限。
    番号(Option<コンポーネントの欄の番号>, Option<コンポーネントの欄の番号>),
    /// 目録にある選択肢。
    選択肢,
    /// 文の欄。
    文,
    /// 候補の型が実装すべきtrait。省略すれば条件はない。
    プレハブの参照(Option<ゲームの物のtraitの不変の識別子>),
}
impl 公開パラメータの許す範囲 {
    pub(crate) fn 下限が上限を超えるか(&self) -> bool {
        match self {
            Self::長さ(下限, 上限) => 下限.zip(*上限).is_some_and(|(下, 上)| 下.メートル() > 上.メートル()),
            Self::角度(下限, 上限) => 下限.zip(*上限).is_some_and(|(下, 上)| 下.ラジアン() > 上.ラジアン()),
            Self::番号(下限, 上限) => 下限.zip(*上限).is_some_and(|(下, 上)| 下.番号() > 上.番号()),
            Self::選択肢 | Self::文 | Self::プレハブの参照(_) => false,
        }
    }
}
impl blitz_design::M不変Data for 公開パラメータの許す範囲 {}
impl blitz_design::MValueObject for 公開パラメータの許す範囲 {}
