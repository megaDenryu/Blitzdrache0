//! @explain @purpose @contract 目録のファイルの素データ: 目録のファイルに書く JSON の形。目録の型を直に serde へ渡さず、この形を通して読むのは、読むときに目録の生成処理(識別子と欄の名前の重なり・欄が求める相手・既定値と範囲の検査)を全部通すためである。
//! 書き出すときは目録を分解して受け取るため、目録にフィールドを足すと、ここで変換漏れがコンパイルエラーになる。
//! 注意: この形を変えたら、目録の開発バージョンを上げる。

use serde::{Deserialize, Serialize};

use super::目録;
use crate::目録の形::{ゲームのコンポーネントの記述の素データ, ゲームの物の型の記述の素データ};
use crate::{ゲームの物のtraitの記述, 目録のファイルの内容破損Error, 目録の形式のバージョン};

// @proof 目録のファイルの素データとは、目録のファイルに書く JSON の形のことである。
#[derive(Serialize, Deserialize)]
pub(super) struct 目録のファイルの素データ {
    形式のバージョン: 目録の形式のバージョン,
    ゲームの物のtraitの記述list: Vec<ゲームの物のtraitの記述>,
    ゲームの物の型の記述list: Vec<ゲームの物の型の記述の素データ>,
    ゲームのコンポーネントの記述list: Vec<ゲームのコンポーネントの記述の素データ>,
}

// @proof @purpose 形式のバージョンだけの素データとは、目録のファイルから形式のバージョンだけを読むときの形のことである。形の残りが変わったファイルでも、バージョンが合わないことを先に言える。
#[derive(Deserialize)]
pub(super) struct 形式のバージョンだけの素データ {
    形式のバージョン: 目録の形式のバージョン,
}

impl 目録のファイルの素データ {
    // @explain 目録から、読み書きするバージョンを付けたファイルの形を作る。
    pub(super) fn from目録(元の目録: &目録) -> Self {
        let 目録 {
            ゲームの物のtraitの記述list,
            ゲームの物の型の記述list,
            ゲームのコンポーネントの記述list,
        } = 元の目録;
        Self {
            形式のバージョン: 目録の形式のバージョン::読み書きするバージョン,
            ゲームの物のtraitの記述list: ゲームの物のtraitの記述list.clone(),
            ゲームの物の型の記述list: ゲームの物の型の記述list.iter().map(ゲームの物の型の記述の素データ::from記述).collect(),
            ゲームのコンポーネントの記述list: ゲームのコンポーネントの記述list.iter().map(ゲームのコンポーネントの記述の素データ::from記述).collect(),
        }
    }

    // @explain @contract ファイルから読み込んだ形を、目録の生成処理を通して目録にする。形式のバージョンは、呼び出し側が先に確認している。
    pub(super) fn try_into目録(self) -> Result<目録, 目録のファイルの内容破損Error> {
        let Self {
            形式のバージョン: _,
            ゲームの物のtraitの記述list,
            ゲームの物の型の記述list,
            ゲームのコンポーネントの記述list,
        } = self;
        let ゲームの物の型の記述list = ゲームの物の型の記述list.into_iter().map(ゲームの物の型の記述の素データ::try_into記述).collect::<Result<Vec<_>, _>>()?;
        let ゲームのコンポーネントの記述list = ゲームのコンポーネントの記述list.into_iter().map(ゲームのコンポーネントの記述の素データ::try_into記述).collect::<Result<Vec<_>, _>>()?;
        目録::try_from記述list(ゲームの物の型の記述list, ゲームのコンポーネントの記述list, ゲームの物のtraitの記述list).map_err(目録のファイルの内容破損Error::from)
    }
}

impl 形式のバージョンだけの素データ {
    // @explain ファイルに書いてあった形式のバージョン。
    pub(super) fn 形式のバージョン(&self) -> 目録の形式のバージョン {
        self.形式のバージョン
    }
}
