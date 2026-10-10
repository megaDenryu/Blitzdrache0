//! ルートの作り方: 絶対ディレクトリパスを外の世界(起動引数・ダイアログ・OS・環境変数・ビルド)から作る7つの関連関数。呼ばれるのは、ルートが決まった時点(起動・ダイアログで選んだ時点)の1回だけである。
//!
//! どの関連関数も作る時点で `std::path::absolute` で絶対パスへ直す。作業ディレクトリへの依存は、この1回に閉じる。
//! OSのフォントのディレクトリは、Windowsでは環境変数 `WINDIR` の下の `Fonts` を、それ以外ではOSが決めた場所を指す。
//! 実行ファイルの置き場は、いま動いている実行ファイルが置かれたディレクトリであり、作業ディレクトリに依らない既定の置き場を導く起点になる。

use std::path::PathBuf;

use super::super::ルートを作れない理由def::ルートの生成Error;
use super::絶対ディレクトリパス;

#[cfg(windows)]
const フォントを置くディレクトリの名前: &str = "Fonts";
#[cfg(target_os = "macos")]
const フォントのディレクトリ: &str = "/System/Library/Fonts";
#[cfg(all(unix, not(target_os = "macos")))]
const フォントのディレクトリ: &str = "/usr/share/fonts";

impl 絶対ディレクトリパス {
    /// 起動引数が名指したディレクトリ。相対パスなら作業ディレクトリを基準に絶対パスへ直す。
    pub fn try_from起動引数(引数: impl Into<PathBuf>) -> Result<Self, ルートの生成Error> {
        Self::try_fromパス(引数.into())
    }

    /// OS標準のダイアログで選ばれたディレクトリ。
    pub fn try_fromダイアログで選ばれたもの(選ばれたもの: impl Into<PathBuf>) -> Result<Self, ルートの生成Error> {
        Self::try_fromパス(選ばれたもの.into())
    }

    /// OSの一時ディレクトリ。
    pub fn try_osの一時ディレクトリ() -> Result<Self, ルートの生成Error> {
        Self::try_fromパス(std::env::temp_dir())
    }

    /// OSのフォントのディレクトリ。
    #[cfg(windows)]
    pub fn try_osのフォントのディレクトリ() -> Result<Self, ルートの生成Error> {
        let windowsのディレクトリ = std::env::var_os("WINDIR").ok_or(ルートの生成Error::フォントのディレクトリが分からない)?;
        Self::try_fromパス(PathBuf::from(windowsのディレクトリ).join(フォントを置くディレクトリの名前))
    }

    /// OSのフォントのディレクトリ。
    #[cfg(not(windows))]
    pub fn try_osのフォントのディレクトリ() -> Result<Self, ルートの生成Error> {
        Self::try_fromパス(PathBuf::from(フォントのディレクトリ))
    }

    /// 環境変数が名指したディレクトリ(`VULKAN_SDK` など、外の道具の置き場を利用者の環境が教えるもの)。相対パスなら作業ディレクトリを基準に絶対パスへ直す。
    pub fn try_from環境変数(変数名: &str) -> Result<Self, ルートの生成Error> {
        let 値 = std::env::var_os(変数名).ok_or_else(|| ルートの生成Error::環境変数が無い { 変数名: 変数名.to_string() })?;
        Self::try_fromパス(PathBuf::from(値))
    }

    /// ビルドのときに cargo が埋め込んだ絶対パス(`env!("CARGO_MANIFEST_DIR")`)が指すディレクトリ。ソースのチェックアウトの中の場所を、作業ディレクトリにも実行ファイルの置き場にも依らずに指す。
    pub fn try_fromビルド時に埋め込んだパス(埋め込んだパス: &'static str) -> Result<Self, ルートの生成Error> {
        Self::try_fromパス(PathBuf::from(埋め込んだパス))
    }

    /// いま動いている実行ファイルが置かれたディレクトリ。
    pub fn try_実行ファイルの置き場() -> Result<Self, ルートの生成Error> {
        let 実行ファイル = std::env::current_exe().map_err(|誤り| ルートの生成Error::実行ファイルの場所が分からない { 事由: 誤り.to_string() })?;
        let 置き場 = 実行ファイル.parent().ok_or_else(|| ルートの生成Error::実行ファイルの場所が分からない {
            事由: format!("{} に親のディレクトリが無い", 実行ファイル.display()),
        })?;
        Self::try_fromパス(置き場.to_path_buf())
    }

    // 環境変数が並べたディレクトリの並びも、1件ずつこれで絶対パスへ直す。
    pub(crate) fn try_fromパス(パス: PathBuf) -> Result<Self, ルートの生成Error> {
        if パス.as_os_str().is_empty() {
            return Err(ルートの生成Error::空である);
        }
        std::path::absolute(&パス).map(Self::from絶対のパス).map_err(|誤り| ルートの生成Error::絶対パスにできない {
            元のパス: パス.display().to_string(),
            事由: 誤り.to_string(),
        })
    }
}
