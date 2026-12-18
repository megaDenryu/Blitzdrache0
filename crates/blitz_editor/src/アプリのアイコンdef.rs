//! @explain @purpose @see アプリのアイコン: ビルドスクリプトが実行ファイルへ埋め込んだアイコンを読み、ウインドウのタイトルバーとタスクバーのアイコンにする。
//!
//! アイコンを埋め込むのは Windows 向けのビルドだけであるため、このモジュールは Windows 向けのビルドでだけ宣言する。
//! 実行ファイルの中のリソースから読むのは、インストールした実行ファイルがリポジトリの中のファイルを読まないためであり、画像の復号の依存を足さないためでもある(参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断9」)。

use winit::platform::windows::{IconExtWindows, WindowAttributesExtWindows};
use winit::window::{Icon, WindowAttributes};

use crate::アイコンのリソースの番号の定義::アイコンのリソースの番号;

pub(crate) enum アプリのアイコン {
    読めた(Icon),
    読めなかった,
}

impl アプリのアイコン {
    /// @explain @purpose @external 実行ファイルのリソースからアプリのアイコンを読む。読めなかったときは理由を標準エラー出力へ出す。アイコンが無くても編集はできるため、ウインドウは開く。
    /// 大きさを指定しないのは、Windows の既定の大きさで読ませ、タイトルバーとタスクバーのそれぞれで OS に縮めさせるためである。
    pub(crate) fn from実行ファイル() -> Self {
        match Icon::from_resource(アイコンのリソースの番号::アプリのアイコン.値(), None) {
            Ok(アイコン) => Self::読めた(アイコン),
            Err(エラー) => {
                eprintln!("[blitz_editor] 実行ファイルに埋め込んだアプリのアイコンを読めなかった: {エラー}。アイコンを付けずにウインドウを開く");
                Self::読めなかった
            }
        }
    }

    /// @explain ウインドウの属性へ、タイトルバーのアイコンとタスクバーのアイコンを付けた値を返す。読めなかったときは属性をそのまま返す。
    pub(crate) fn ウインドウの属性へ付ける(self, 属性: WindowAttributes) -> WindowAttributes {
        match self {
            Self::読めた(アイコン) => 属性.with_window_icon(Some(アイコン.clone())).with_taskbar_icon(Some(アイコン)),
            Self::読めなかった => 属性,
        }
    }
}
