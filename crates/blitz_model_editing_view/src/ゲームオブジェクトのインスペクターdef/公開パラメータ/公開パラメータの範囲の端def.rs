//! 下限と上限の表示と入力を、保存する範囲の型につなぐ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::{画面の文, 画面の理由};
use blitz_game_catalog::{コンポーネントの欄の番号, コンポーネントの欄の角度, コンポーネントの欄の長さ};
use blitz_prefab_editing_core::公開パラメータの許す範囲;

use super::公開パラメータの値の入力::入力し直す理由;

/// 公開パラメータの範囲の端とは、数の範囲の下限と上限のどちらかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum 公開パラメータの範囲の端 {
    下限,
    上限,
}

impl M不変Data for 公開パラメータの範囲の端 {}
impl MValueObject for 公開パラメータの範囲の端 {}

impl 公開パラメータの範囲の端 {
    pub(super) const 全部: [Self; 2] = [Self::下限, Self::上限];

    pub(super) fn 見出し(self) -> &'static str {
        match self {
            Self::下限 => "下限",
            Self::上限 => "上限",
        }
    }

    pub(super) fn find欄の値と単位(self, 範囲: &公開パラメータの許す範囲) -> Option<(String, &'static str)> {
        use 公開パラメータの許す範囲::{プレハブの参照, 文, 番号, 角度, 選択肢, 長さ};
        match 範囲 {
            長さ(下限, 上限) => Some((self.選ぶ(*下限, *上限).map(|値| 値.メートル().to_string()).unwrap_or_default(), "m")),
            角度(下限, 上限) => Some((self.選ぶ(*下限, *上限).map(|値| 値.ラジアン().to_degrees().to_string()).unwrap_or_default(), "°")),
            番号(下限, 上限) => Some((self.選ぶ(*下限, *上限).map(|値| 値.番号().to_string()).unwrap_or_default(), "")),
            選択肢 | 文 | プレハブの参照(_) => None,
        }
    }

    pub(super) fn try_calc変更した範囲(self, 範囲: &公開パラメータの許す範囲, 入力: &str) -> Result<公開パラメータの許す範囲, 画面の理由> {
        use 公開パラメータの許す範囲::{プレハブの参照, 文, 番号, 角度, 選択肢, 長さ};
        let 入力 = 入力.trim();
        // 角度を度で読み直しただけでラジアンの値が変わることを避ける。
        if self.find欄の値と単位(範囲).is_some_and(|(今の値, _)| 今の値 == 入力) {
            return Ok(範囲.clone());
        }
        match *範囲 {
            長さ(下限, 上限) => {
                let 新しい値 = try_calc有限な数(入力, コンポーネントの欄の長さ::try_fromメートル)?;
                let (下限, 上限) = self.置き換える(下限, 上限, 新しい値);
                Ok(長さ(下限, 上限))
            }
            角度(下限, 上限) => {
                let 新しい値 = try_calc有限な数(入力, |度| コンポーネントの欄の角度::try_fromラジアン(度.to_radians()))?;
                let (下限, 上限) = self.置き換える(下限, 上限, 新しい値);
                Ok(角度(下限, 上限))
            }
            番号(下限, 上限) => {
                let 新しい値 = (!入力.is_empty())
                    .then(|| 入力.parse::<u32>().map(コンポーネントの欄の番号::from番号))
                    .transpose()
                    .map_err(|_| 入力し直す理由("番号の範囲には0以上の32ビット整数を入力してください。"))?;
                let (下限, 上限) = self.置き換える(下限, 上限, 新しい値);
                Ok(番号(下限, 上限))
            }
            選択肢 | 文 | プレハブの参照(_) => Err(画面の理由::new(画面の文::from定数("この宣言には数の範囲がありません。"))),
        }
    }

    fn 選ぶ<T>(self, 下限: T, 上限: T) -> T {
        match self {
            Self::下限 => 下限,
            Self::上限 => 上限,
        }
    }

    fn 置き換える<T>(self, 下限: T, 上限: T, 新しい値: T) -> (T, T) {
        match self {
            Self::下限 => (新しい値, 上限),
            Self::上限 => (下限, 新しい値),
        }
    }
}

fn try_calc有限な数<T, E>(入力: &str, 作る: impl FnOnce(f64) -> Result<T, E>) -> Result<Option<T>, 画面の理由> {
    if 入力.is_empty() {
        return Ok(None);
    }
    let 数 = 入力.parse::<f64>().map_err(|_| 入力し直す理由("有限な数を入力してください。"))?;
    作る(数).map(Some).map_err(|_| 入力し直す理由("有限な数を入力してください。"))
}
