//! @explain @see @contract @external @coupled エディターの実行ファイルへ、アプリのアイコンを Windows のリソースとして埋め込むビルドスクリプト。
//!
//! 埋め込んだアイコンは、エクスプローラー・ショートカット・タスクバーが実行ファイルのアイコンとして出し、エディターはウインドウのタイトルバーとタスクバーのアイコンとして読む(`src/アプリのアイコンの定義.rs`)。
//! 埋め込むのは Windows 向けのビルドだけであり、ほかの OS 向けのビルドでは何もしない。リソースの組み立てに Windows SDK の rc.exe(GNU の道具なら windres)を使う。
//! エンジンの共有DLL(`blitz_engine_shared`)も、`Cargo.toml` の `build` でこのファイルを自分のビルドスクリプトにする。開発中のビルドでは winit が共有DLLに入り、winit の `Icon::from_resource` は winit が入ったモジュールの像の先頭(`__ImageBase`)からリソースを探すため、共有DLLにも同じアイコンを同じ番号で埋め込む。写しを持たない。
//! アイコンのファイルの正本はインストーラーの材料フォルダーの下の `icon` にあり、インストーラーの定義(`installer/blitz_editor.iss`)も同じファイルを setup.exe のアイコンに使う。
//! 前提: リポジトリの中のファイルを読むのはビルドの時だけである。インストールした実行ファイルは自分の中のリソースを読み、リポジトリを読まない(参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断9」)。

#[path = "src/アイコンのリソースの番号の定義.rs"]
mod アイコンのリソースの番号の定義;

use std::env;
use std::fmt;
use std::fs::File;
use std::io::Read;
use std::process::ExitCode;

use blitz_file::{ルートの生成Error, 絶対ディレクトリパス, 絶対ファイルパス};

use アイコンのリソースの番号の定義::アイコンのリソースの番号;

blitz_file::パスの木! {
    /// @explain リポジトリのルートの中の、実行ファイルへ埋め込むアプリのアイコン。
    リポジトリの中のアイコンのパス {
        インストーラーの材料: ディレクトリ(インストーラーの材料のパス) = "installer" {
            アイコンフォルダー: ディレクトリ(アイコンフォルダーのパス) = "icon" {
                /// @explain 16から256画素の大きさを持つアプリのアイコン。
                アプリのアイコン: ファイル = "blitz_editor.ico",
            },
        },
    }
}

/// @external @explain Git LFS の参照情報(実体の代わりにGitへ入るテキスト)の先頭の行。アイコンの ico がこの文字列で始まっていれば、LFS の実体を取り出していない。
const LFSの参照情報の先頭の行: &[u8] = b"version https://git-lfs.github.com/spec/v1";
/// @purpose 参照情報かを見分けるために読む先頭のバイト数の上限。実体の ico は大きいため、全体を読まない。
const 先頭を読むバイト数の上限: u64 = 64;

// @external @purpose mainがResultを返すとCargoにはエラーのDebug形式だけが出るため、エラーはDisplay形式で標準エラー出力へ書き、失敗の終了コードで終える。
fn main() -> ExitCode {
    match try_対象がwindowsならアイコンを埋め込む() {
        Ok(()) => ExitCode::SUCCESS,
        Err(エラー) => {
            eprintln!("{エラー}");
            ExitCode::FAILURE
        }
    }
}

fn try_対象がwindowsならアイコンを埋め込む() -> Result<(), アイコンの埋め込みError> {
    if try_環境変数を読む("CARGO_CFG_TARGET_OS")? != "windows" {
        return Ok(());
    }
    let クレートフォルダー = 絶対ディレクトリパス::try_from環境変数("CARGO_MANIFEST_DIR").map_err(アイコンの埋め込みError::クレートフォルダーを読めなかった)?;
    let アイコン = アイコンのファイルのパス::try_fromクレートフォルダー(クレートフォルダー)?;
    アイコン.変わったら埋め込み直すようビルドへ登録する();
    let 番号 = アイコンのリソースの番号::アプリのアイコン.値().to_string();
    winresource::WindowsResource::new()
        .set_icon_with_id(アイコン.try_リソースの定義へ書く表記()?, &番号)
        .compile()
        .map_err(|エラー| アイコンの埋め込みError::リソースを組み立てられなかった { エラー })
}

fn try_環境変数を読む(名前: &'static str) -> Result<String, アイコンの埋め込みError> {
    env::var(名前).map_err(|エラー| アイコンの埋め込みError::環境変数を読めなかった { 名前, エラー })
}

/// @explain アイコンのファイルのパスとは、実行ファイルへ埋め込むアプリのアイコン(複数の大きさを持つ ico)の絶対パスのことである。
struct アイコンのファイルのパス(絶対ファイルパス);

impl アイコンのファイルのパス {
    /// @explain @coupled クレートフォルダー(`crates/blitz_editor` か `crates/blitz_engine_shared`)から2つ上のリポジトリルートを求め、その下のインストーラーの材料フォルダーの `icon` の ico を指す。無いときと、LFS の参照情報のままで実体を取り出していないときは、型付きエラーを返す。
    fn try_fromクレートフォルダー(クレートフォルダー: 絶対ディレクトリパス) -> Result<Self, アイコンの埋め込みError> {
        let リポジトリルート = クレートフォルダー
            .親のディレクトリ()
            .and_then(|クレートの並び| クレートの並び.親のディレクトリ())
            .ok_or_else(|| アイコンの埋め込みError::リポジトリルートを求められない {
                クレートフォルダー: クレートフォルダー.clone(),
            })?;
        let パス = リポジトリの中のアイコンのパス::ルートから組み立てる(リポジトリルート).インストーラーの材料().アイコンフォルダー().アプリのアイコン().clone();
        if !パス.在るか() {
            return Err(アイコンの埋め込みError::アイコンのファイルが無い { パス });
        }
        let アイコン = Self(パス);
        アイコン.check実体を取り出してある()?;
        Ok(アイコン)
    }

    /// @explain @purpose ファイルの先頭が LFS の参照情報の行なら、実体を取り出していないとして型付きエラーを返す。LFS を展開していない作業ツリーで、rc.exe の失敗という別の案内が出ないようにするためである。
    fn check実体を取り出してある(&self) -> Result<(), アイコンの埋め込みError> {
        let 先頭 = self.try_read先頭のバイト列().map_err(|エラー| アイコンの埋め込みError::アイコンのファイルを読めなかった { パス: self.0.clone(), エラー })?;
        if 先頭.starts_with(LFSの参照情報の先頭の行) {
            Err(アイコンの埋め込みError::アイコンが参照情報のまま { パス: self.0.clone() })
        } else {
            Ok(())
        }
    }

    fn try_read先頭のバイト列(&self) -> std::io::Result<Vec<u8>> {
        let mut 先頭 = Vec::new();
        File::open(self.0.外部の道具へ渡すパス())?.take(先頭を読むバイト数の上限).read_to_end(&mut 先頭)?;
        Ok(先頭)
    }

    fn 変わったら埋め込み直すようビルドへ登録する(&self) {
        println!("cargo:rerun-if-changed={}", self.0);
    }

    /// @explain @external リソースの定義(rc ファイル)へ書く表記。rc ファイルへ書けるのは UTF-8 の文字列だけであるため、そうでないパスは型付きエラーにする。
    fn try_リソースの定義へ書く表記(&self) -> Result<&str, アイコンの埋め込みError> {
        self.0.外部の道具へ渡すパス().to_str().ok_or_else(|| アイコンの埋め込みError::パスを文字列にできない { パス: self.0.clone() })
    }
}

enum アイコンの埋め込みError {
    環境変数を読めなかった { 名前: &'static str, エラー: env::VarError },
    クレートフォルダーを読めなかった(ルートの生成Error),
    リポジトリルートを求められない { クレートフォルダー: 絶対ディレクトリパス },
    アイコンのファイルが無い { パス: 絶対ファイルパス },
    アイコンのファイルを読めなかった { パス: 絶対ファイルパス, エラー: std::io::Error },
    アイコンが参照情報のまま { パス: 絶対ファイルパス },
    パスを文字列にできない { パス: 絶対ファイルパス },
    リソースを組み立てられなかった { エラー: std::io::Error },
}

impl fmt::Display for アイコンの埋め込みError {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::環境変数を読めなかった { 名前, エラー } => write!(書き手, "cargo が渡すはずの環境変数 {名前} を読めなかった: {エラー}"),
            Self::クレートフォルダーを読めなかった(理由) => write!(書き手, "cargo が渡す CARGO_MANIFEST_DIR からクレートフォルダーを作れなかった: {理由}"),
            Self::リポジトリルートを求められない { クレートフォルダー } => write!(書き手, "クレートフォルダー {} から2つ上のリポジトリルートを求められない", クレートフォルダー),
            Self::アイコンのファイルが無い { パス } => write!(書き手, "実行ファイルへ埋め込むアプリのアイコン {} が無い。16から256画素の大きさを持つ ico を置いてからビルドし直す", パス),
            Self::アイコンのファイルを読めなかった { パス, エラー } => write!(書き手, "アプリのアイコン {} の先頭を読めなかった: {}", パス, エラー),
            Self::アイコンが参照情報のまま { パス } => write!(
                書き手,
                "アプリのアイコン {} が Git LFS の参照情報のままで、実体を取り出していない。リポジトリのルートで `git lfs pull` を打ってからビルドし直す(初回の clone は README の「アセットの保管(Git LFS)とclone」の手順)",
                パス
            ),
            Self::パスを文字列にできない { パス } => write!(書き手, "アプリのアイコンのパス {} を UTF-8 の文字列にできず、リソースの定義へ書けない", パス),
            Self::リソースを組み立てられなかった { エラー } => write!(書き手, "アプリのアイコンのリソースを組み立てられなかった(Windows SDK の rc.exe が要る): {エラー}"),
        }
    }
}
