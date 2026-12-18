//! @explain @contract @purpose 絶対ファイルパス: 実際のファイルを絶対パスで表す値。絶対ディレクトリパスへ相対ファイルパスを繋いだものか、雛形へ鍵を入れたものか、ディレクトリの中身を並べた項目か、外から渡されたファイル(起動引数・ダイアログ)からしか作れない。
//!
//! ファイルの読み書き(読む・一時ファイル経由で書く・別のファイルへコピーする・別の場所へ移す・在るかを問う)はこの型のメソッドが持つ。開いて書き込み先か読み元を得る操作は `ファイルの開き方` が持ち、基準のディレクトリからの相対を計算する操作は `相対ファイルパス` が持つ。この型へメソッドを足し続けると、ファイルを使う操作のたびにこの型が育つためである。生の `Path` を外へ出すのは `外部の道具へ渡すパス` の1つだけである。
//! `AsRef<Path>` と `Deref<Target = Path>` を実装しない理由は絶対ディレクトリパスと同じである。

#[path = "絶対ファイルパスdef/ディレクトリの下にある実体の確認.rs"]
mod ディレクトリの下にある実体の確認;
#[path = "絶対ファイルパスdef/名前と拡張子の扱い.rs"]
mod 名前と拡張子の扱い;
#[path = "絶対ファイルパスdef/外から渡されたファイルの作り方.rs"]
mod 外から渡されたファイルの作り方;

use std::fmt;
use std::path::{Path, PathBuf};

use super::ファイルの大きさと最終更新時刻def::ファイルの大きさと最終更新時刻;
use super::一時ファイル経由の書き込みdef::一時ファイル経由の書き込み;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 絶対ファイルパス(PathBuf);

impl 絶対ファイルパス {
    // @contract 注意: 渡すパスは絶対パスでなければならない。呼ぶのは、相対パスを繋ぐメソッドと、雛形と、中身を並べるメソッドと、中身を写す操作だけである。
    pub(crate) fn from絶対のパス(パス: PathBuf) -> Self {
        Self(パス)
    }

    pub fn try_readバイト列(&self) -> std::io::Result<Vec<u8>> {
        std::fs::read(&self.0)
    }

    /// @explain 中身をすべてUTF-8の文字列として読む。
    pub fn try_read文字列(&self) -> std::io::Result<String> {
        std::fs::read_to_string(&self.0)
    }

    /// @explain @contract 同じディレクトリの一時ファイルへ書いてから改名する。親のディレクトリが無ければ入出力の失敗になる。
    pub fn try_一時ファイル経由で書き込む(&self, 内容: &[u8]) -> std::io::Result<()> {
        一時ファイル経由の書き込み::親のディレクトリを作らない書き込み.try_書き込む(&self.0, 内容)
    }

    /// @explain 親のディレクトリが無ければ作り、同じディレクトリの一時ファイルへ書いてから改名する。
    pub fn try_親のディレクトリを作って一時ファイル経由で書き込む(&self, 内容: &[u8]) -> std::io::Result<()> {
        一時ファイル経由の書き込み::親のディレクトリを作る書き込み.try_書き込む(&self.0, 内容)
    }

    /// @explain 中身をコピー先のファイルへコピーする。コピー先が在れば上書きする。返すのはコピーしたバイト数である。
    pub fn try_別のファイルへコピーする(&self, コピー先: &Self) -> std::io::Result<u64> {
        std::fs::copy(&self.0, &コピー先.0)
    }

    /// @explain @contract 中身をすべて読み、コピー先と同じディレクトリの一時ファイルへ書いてから改名してコピーする。コピー先が在れば上書きし、書く途中の中身をコピー先として見せない。このファイルが無いか、コピー先の親のディレクトリが無ければ、入出力の失敗になる。
    pub fn try_一時ファイル経由でコピーする(&self, コピー先: &Self) -> std::io::Result<()> {
        コピー先.try_一時ファイル経由で書き込む(&self.try_readバイト列()?)
    }

    pub fn 在るか(&self) -> bool {
        self.0.is_file()
    }

    /// @explain このファイルのバイト数と最後に書き換えた時刻を、中身を読まずに1回の問い合わせで読む。大きなファイルでも計算コストは変わらない。
    pub fn try_大きさと最終更新時刻を読む(&self) -> std::io::Result<ファイルの大きさと最終更新時刻> {
        ファイルの大きさと最終更新時刻::try_fromファイルシステムの属性(&std::fs::metadata(&self.0)?)
    }

    /// @explain このファイルを指定した場所へ移す。指定先にファイルがあれば置き換える。
    pub fn try_別の場所へ移す(&self, 移動先: &絶対ファイルパス) -> std::io::Result<()> {
        std::fs::rename(&self.0, &移動先.0)
    }

    pub fn try_消す(&self) -> std::io::Result<()> {
        std::fs::remove_file(&self.0)
    }

    /// @explain このファイルがあれば消す。無ければ削除済みとして扱う。
    pub fn try_あれば消す(&self) -> std::io::Result<()> {
        match self.try_消す() {
            Err(失敗) if 失敗.kind() == std::io::ErrorKind::NotFound => Ok(()),
            結果 => 結果,
        }
    }

    /// @explain @contract @see 標準ライブラリや外部のクレートへ生のパスを渡すためのパス。
    ///
    /// 注意: パスを組み立てるために使ってはならない。使ってよいのは、`Path` しか受け取らない外部の道具(標準ライブラリ・外部のクレート・別のプロセスの引数)へ渡す1か所だけである(`_doc/設計/パスの宣言.md`)。
    pub fn 外部の道具へ渡すパス(&self) -> &Path {
        &self.0
    }

    /// @explain @contract 親のディレクトリが無ければ作り、バイト列の列を1つの配列へつなげずに順に同じディレクトリの一時ファイルへ書き、sync_all でディスクへ届けてから改名する。
    /// 返すのは、sync_all の後、閉じる前の一時ファイルから取った大きさと最終更新時刻である。取れなかったときは `None` を返す。
    pub fn try_親のディレクトリを作って一時ファイル経由でバイト列listを書いてディスクへ届ける(&self, バイト列list: &[&[u8]]) -> std::io::Result<Option<ファイルの大きさと最終更新時刻>> {
        一時ファイル経由の書き込み::親のディレクトリを作る書き込み.try_バイト列listを書いてディスクへ届ける(&self.0, バイト列list)
    }
}

impl fmt::Display for 絶対ファイルパス {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "{}", self.0.display())
    }
}
