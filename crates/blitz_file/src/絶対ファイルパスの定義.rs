//! 絶対ファイルパス: 実際のファイルを絶対パスで表す値。絶対ディレクトリパスへ相対ファイルパスを繋いだものか、雛形へ鍵を入れたものか、ディレクトリの中身を並べた項目か、外から渡されたファイル(起動引数・ダイアログ)からしか作れない。
//!
//! ファイルの読み書き(読む・一時ファイル経由で書く・別のファイルへ写す・在るかを問う)はこの型のメソッドが持つ。生の `Path` を外へ出すのは `外部の道具へ渡すパス` の1つだけである。
//! `AsRef<Path>` と `Deref<Target = Path>` を実装しない理由は絶対ディレクトリパスと同じである。

#[path = "絶対ファイルパスの定義/ディレクトリからの相対の求め方.rs"]
mod ディレクトリからの相対の求め方;
#[path = "絶対ファイルパスの定義/名前と拡張子の扱い.rs"]
mod 名前と拡張子の扱い;
#[path = "絶対ファイルパスの定義/外から渡されたファイルの作り方.rs"]
mod 外から渡されたファイルの作り方;
#[path = "絶対ファイルパスの定義/開き方.rs"]
mod 開き方;

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::一時ファイル経由の書き込みの定義::一時ファイル経由の書き込み;

/// 実際のファイル。常に絶対パスである。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 絶対ファイルパス(PathBuf);

impl 絶対ファイルパス {
    // 注意: 渡すパスは絶対パスでなければならない。相対パスを繋ぐ口・雛形・中身を並べる口だけが呼ぶ。
    pub(crate) fn 絶対のパスから作る(パス: PathBuf) -> Self {
        Self(パス)
    }

    /// 中身をすべて読む。
    pub fn 読む(&self) -> std::io::Result<Vec<u8>> {
        std::fs::read(&self.0)
    }

    /// 中身をすべてUTF-8の文字列として読む。
    pub fn 文字列として読む(&self) -> std::io::Result<String> {
        std::fs::read_to_string(&self.0)
    }

    /// 同じディレクトリの一時ファイルへ書いてから改名する。親のディレクトリが無ければ入出力の失敗になる。
    pub fn 一時ファイル経由で書き込む(&self, 内容: &[u8]) -> std::io::Result<()> {
        一時ファイル経由の書き込み::親のディレクトリを作らない書き込み.書き込む(&self.0, 内容)
    }

    /// 親のディレクトリが無ければ作り、同じディレクトリの一時ファイルへ書いてから改名する。
    pub fn 親のディレクトリを作って一時ファイル経由で書き込む(&self, 内容: &[u8]) -> std::io::Result<()> {
        一時ファイル経由の書き込み::親のディレクトリを作る書き込み.書き込む(&self.0, 内容)
    }

    /// 中身を写し先のファイルへ写す。写し先が在れば上書きする。返すのは写したバイト数である。
    pub fn 別のファイルへ写す(&self, 写し先: &Self) -> std::io::Result<u64> {
        std::fs::copy(&self.0, &写し先.0)
    }

    /// このファイルが在るか。
    pub fn 在るか(&self) -> bool {
        self.0.is_file()
    }

    /// このファイルを最後に書き換えた時刻。
    pub fn 最終更新時刻(&self) -> std::io::Result<SystemTime> {
        std::fs::metadata(&self.0)?.modified()
    }

    /// このファイルのバイト数。中身を読まずに測るため、大きなファイルでも費用は変わらない。
    pub fn バイト数(&self) -> std::io::Result<u64> {
        Ok(std::fs::metadata(&self.0)?.len())
    }

    /// このファイルを消す。
    pub fn 消す(&self) -> std::io::Result<()> {
        std::fs::remove_file(&self.0)
    }

    /// 標準ライブラリや外部のクレートへ生のパスを渡すためのパス。
    ///
    /// 注意: パスを組み立てるために使ってはならない。使ってよいのは、`Path` しか受け取らない外部の道具(標準ライブラリ・外部のクレート・別のプロセスの引数)へ渡す1か所だけである(`_doc/設計/パスの宣言.md`)。
    pub fn 外部の道具へ渡すパス(&self) -> &Path {
        &self.0
    }
}

impl fmt::Display for 絶対ファイルパス {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "{}", self.0.display())
    }
}
