//! @proof @contract 宣言の種類ごとに許す範囲。数値は目録と同じ有限な値を持つ。
use crate::公開パラメータの値Kind;
use blitz_game_catalog::{
    ゲームの物のtraitの不変の識別子, コンポーネントの欄の値, コンポーネントの欄の値Kind, コンポーネントの欄の番号, コンポーネントの欄の角度, コンポーネントの欄の長さ, 範囲の端と比べる数
};
use serde::{Deserialize, Serialize};
/// @contract 数の下限と上限はそれぞれ省略できる。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum 公開パラメータの許す範囲 {
    /// @proof 長さの下限と上限。
    長さ(Option<コンポーネントの欄の長さ>, Option<コンポーネントの欄の長さ>),
    /// @proof 角度の下限と上限。
    角度(Option<コンポーネントの欄の角度>, Option<コンポーネントの欄の角度>),
    /// @proof 番号の下限と上限。
    番号(Option<コンポーネントの欄の番号>, Option<コンポーネントの欄の番号>),
    /// @proof 目録にある選択肢。
    選択肢,
    文,
    /// @contract 候補の型が実装すべきtrait。省略すれば条件はない。
    プレハブの参照(Option<ゲームの物のtraitの不変の識別子>),
}
impl 公開パラメータの許す範囲 {
    /// @proof この範囲を持つ宣言が受け入れる値の種類。
    pub fn 値の種類(&self) -> 公開パラメータの値Kind {
        match self {
            Self::長さ(..) => 公開パラメータの値Kind::欄の値(コンポーネントの欄の値Kind::長さ),
            Self::角度(..) => 公開パラメータの値Kind::欄の値(コンポーネントの欄の値Kind::角度),
            Self::番号(..) => 公開パラメータの値Kind::欄の値(コンポーネントの欄の値Kind::番号),
            Self::選択肢 => 公開パラメータの値Kind::欄の値(コンポーネントの欄の値Kind::選択肢),
            Self::文 => 公開パラメータの値Kind::欄の値(コンポーネントの欄の値Kind::文),
            Self::プレハブの参照(_) => 公開パラメータの値Kind::プレハブの参照,
        }
    }

    /// @contract 欄の値が、この範囲と同じ種類で、範囲に入るか。端の値と等しい値は入る。選択肢と文の範囲は、同じ種類なら入る。プレハブの参照の範囲には、欄の値は入らない。
    pub fn 許すか(&self, 値: &コンポーネントの欄の値) -> bool {
        match self {
            Self::長さ(下限, 上限) => matches!(値, コンポーネントの欄の値::長さ(長さ) if 端に収まるか(*長さ, *下限, *上限)),
            Self::角度(下限, 上限) => matches!(値, コンポーネントの欄の値::角度(角度) if 端に収まるか(*角度, *下限, *上限)),
            Self::番号(下限, 上限) => matches!(値, コンポーネントの欄の値::番号(番号) if 端に収まるか(*番号, *下限, *上限)),
            Self::選択肢 => matches!(値, コンポーネントの欄の値::選択肢(_)),
            Self::文 => matches!(値, コンポーネントの欄の値::文(_)),
            Self::プレハブの参照(_) => false,
        }
    }

    /// @explain @contract 範囲に書いた下限と上限を、欄の値にして並べる。端を書いていない側は並べない。数でない範囲は空である。
    pub fn 端の値list(&self) -> Vec<コンポーネントの欄の値> {
        match self {
            Self::長さ(下限, 上限) => [下限, 上限].into_iter().flatten().map(|端| コンポーネントの欄の値::長さ(*端)).collect(),
            Self::角度(下限, 上限) => [下限, 上限].into_iter().flatten().map(|端| コンポーネントの欄の値::角度(*端)).collect(),
            Self::番号(下限, 上限) => [下限, 上限].into_iter().flatten().map(|端| コンポーネントの欄の値::番号(*端)).collect(),
            Self::選択肢 | Self::文 | Self::プレハブの参照(_) => Vec::new(),
        }
    }

    pub(crate) fn 下限が上限を超えるか(&self) -> bool {
        match self {
            Self::長さ(下限, 上限) => 下限.zip(*上限).is_some_and(|(下, 上)| 下.メートル() > 上.メートル()),
            Self::角度(下限, 上限) => 下限.zip(*上限).is_some_and(|(下, 上)| 下.ラジアン() > 上.ラジアン()),
            Self::番号(下限, 上限) => 下限.zip(*上限).is_some_and(|(下, 上)| 下.番号() > 上.番号()),
            Self::選択肢 | Self::文 | Self::プレハブの参照(_) => false,
        }
    }
}
fn 端に収まるか<数: 範囲の端と比べる数>(値: 数, 下限: Option<数>, 上限: Option<数>) -> bool {
    下限.is_none_or(|下限| 値.下限以上か(下限)) && 上限.is_none_or(|上限| 値.上限以下か(上限))
}
impl blitz_design::M不変Data for 公開パラメータの許す範囲 {}
impl blitz_design::MValueObject for 公開パラメータの許す範囲 {}
