//! ルートの作り方: 絶対ディレクトリパスを外の世界(起動引数・ダイアログ・OS・環境変数・ビルド)から作る8つの関連関数。呼ばれるのは、ルートが決まった時点(起動・ダイアログで選んだ時点)の1回だけである。
//!
//! どの口も作る時点で `std::path::absolute` で絶対パスへ直す。作業ディレクトリへの依存は、この1回に閉じる。
//! OSのフォントのディレクトリは、Windowsでは環境変数 `WINDIR` の下の `Fonts` を、それ以外ではOSが決めた場所を指す。
//! 実行ファイルの置き場は、いま動いている実行ファイルが置かれたディレクトリであり、作業ディレクトリに依らない既定の置き場を導く起点になる。

use std::path::PathBuf;

use super::super::ルートを作れない理由の定義::ルートを作れない理由;
use super::絶対ディレクトリパス;

#[cfg(windows)]
const フォントを置くディレクトリの名前: &str = "Fonts";
#[cfg(target_os = "macos")]
const フォントのディレクトリ: &str = "/System/Library/Fonts";
#[cfg(all(unix, not(target_os = "macos")))]
const フォントのディレクトリ: &str = "/usr/share/fonts";

impl 絶対ディレクトリパス {
    /// 起動引数が名指したディレクトリ。相対パスなら作業ディレクトリを基準に絶対パスへ直す。
    pub fn 起動引数から作る(引数: impl Into<PathBuf>) -> Result<Self, ルートを作れない理由> {
        Self::絶対パスへ直す(引数.into())
    }

    /// OS標準のダイアログで選ばれたディレクトリ。
    pub fn ダイアログで選ばれたものから作る(選ばれたもの: impl Into<PathBuf>) -> Result<Self, ルートを作れない理由> {
        Self::絶対パスへ直す(選ばれたもの.into())
    }

    /// OSの一時ディレクトリ。
    pub fn osの一時ディレクトリ() -> Result<Self, ルートを作れない理由> {
        Self::絶対パスへ直す(std::env::temp_dir())
    }

    /// OSのフォントのディレクトリ。
    #[cfg(windows)]
    pub fn osのフォントのディレクトリ() -> Result<Self, ルートを作れない理由> {
        let windowsのディレクトリ = std::env::var_os("WINDIR").ok_or(ルートを作れない理由::フォントのディレクトリが分からない)?;
        Self::絶対パスへ直す(PathBuf::from(windowsのディレクトリ).join(フォントを置くディレクトリの名前))
    }

    /// OSのフォントのディレクトリ。
    #[cfg(not(windows))]
    pub fn osのフォントのディレクトリ() -> Result<Self, ルートを作れない理由> {
        Self::絶対パスへ直す(PathBuf::from(フォントのディレクトリ))
    }

    /// 環境変数が名指したディレクトリ(`VULKAN_SDK` など、外の道具の置き場を利用者の環境が教えるもの)。相対パスなら作業ディレクトリを基準に絶対パスへ直す。
    pub fn 環境変数から作る(変数名: &str) -> Result<Self, ルートを作れない理由> {
        let 値 = std::env::var_os(変数名).ok_or_else(|| ルートを作れない理由::環境変数が無い { 変数名: 変数名.to_string() })?;
        Self::絶対パスへ直す(PathBuf::from(値))
    }

    /// 環境変数が並べたディレクトリの並び(`PATH` など、OS の区切りで並べた検索の置き場)。変数が無ければ空の並びであり、絶対パスにできない1件は並びから外す。
    pub fn 環境変数の並びから作る(変数名: &str) -> Vec<Self> {
        let 値 = std::env::var_os(変数名).unwrap_or_default();
        std::env::split_paths(&値).filter_map(|パス| Self::絶対パスへ直す(パス).ok()).collect()
    }

    /// ビルドのときに cargo が埋め込んだ絶対パス(`env!("CARGO_MANIFEST_DIR")`)が指すディレクトリ。ソースのチェックアウトの中の場所を、作業ディレクトリにも実行ファイルの置き場にも依らずに指す。
    pub fn ビルド時に埋め込んだパスから作る(埋め込んだパス: &'static str) -> Result<Self, ルートを作れない理由> {
        Self::絶対パスへ直す(PathBuf::from(埋め込んだパス))
    }

    /// いま動いている実行ファイルが置かれたディレクトリ。
    pub fn 実行ファイルの置き場() -> Result<Self, ルートを作れない理由> {
        let 実行ファイル = std::env::current_exe().map_err(|誤り| ルートを作れない理由::実行ファイルの場所が分からない { 事由: 誤り.to_string() })?;
        let 置き場 = 実行ファイル.parent().ok_or_else(|| ルートを作れない理由::実行ファイルの場所が分からない {
            事由: format!("{} に親のディレクトリが無い", 実行ファイル.display()),
        })?;
        Self::絶対パスへ直す(置き場.to_path_buf())
    }

    fn 絶対パスへ直す(パス: PathBuf) -> Result<Self, ルートを作れない理由> {
        if パス.as_os_str().is_empty() {
            return Err(ルートを作れない理由::空である);
        }
        std::path::absolute(&パス).map(Self::絶対のパスから作る).map_err(|誤り| ルートを作れない理由::絶対パスにできない {
            元のパス: パス.display().to_string(),
            事由: 誤り.to_string(),
        })
    }
}
