//! タイムラインのファイルの保存の形。リリースバージョンと開発バージョンの組と中身を JSON で書く。登録されていない種類の名前と、種類のデータのバイトの並びを、保存して読み戻しても変えない(判断5)。
//!
//! 保存できるファイルの実装がこのファイルにあり、保存の形の素データの型と変換は子のモジュールが持つ。素データはこのクレートの中に閉じ、通信に使わない。
//! 読めない理由は、JSON として読めない・バージョン不一致・確認に落ちたの3つを、型付きの `タイムラインのreadError` で分ける。
//! 参照: `_doc/設計/演出のタイムラインの実装の設計.md` の判断5・判断9。

#[path = "保存の形def/クリップ素データdef.rs"]
mod クリップ素データdef;
#[path = "保存の形def/シグナル素データdef.rs"]
mod シグナル素データdef;
#[path = "保存の形def/タイムラインのreaderrordef.rs"]
mod タイムラインのreaderrordef;
#[path = "保存の形def/タイムラインの確認errordef.rs"]
mod タイムラインの確認errordef;
#[path = "保存の形def/タイムライン素データdef.rs"]
mod タイムライン素データdef;
#[path = "保存の形def/トラック素データdef.rs"]
mod トラック素データdef;

use blitz_editor_core::{保存できるファイル, 保存の内容};
use クリップ素データdef::クリップ素データ;
use シグナル素データdef::シグナル素データ;
use タイムライン素データdef::タイムライン素データ;
use トラック素データdef::トラック素データ;

use crate::タイムラインのファイル;

pub use タイムラインのreaderrordef::タイムラインのreadError;
pub use タイムラインの確認errordef::タイムラインの確認Error;

impl 保存できるファイル for タイムラインのファイル {
    type 保存の内容のreadError = タイムラインのreadError;
    type 使い回す符号化結果 = ();

    fn to保存の内容(&self) -> 保存の内容 {
        タイムライン素データ::fromタイムライン(self.タイムライン()).to保存の内容()
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, タイムラインのreadError> {
        Ok(Self::new(タイムライン素データ::try_parseバイト列(内容.バイト列())?.try_intoタイムライン()?))
    }
}
