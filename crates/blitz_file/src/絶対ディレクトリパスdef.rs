//! @explain @contract @purpose 絶対ディレクトリパス: 実際のディレクトリを絶対パスで表す値。ルートの作り方(起動引数・ダイアログ・OSの一時ディレクトリ・OSのフォントのディレクトリ・OSの利用者の設定ディレクトリ・環境変数・ビルド時に埋め込んだパス・実行ファイルのディレクトリ)か、環境変数が並べたディレクトリListか、別の絶対ディレクトリパスへ相対ディレクトリパスを繋いだものか、その親のディレクトリか、そこから上へたどって見つけた cargo のビルドの出力先からしか作れない。
//!
//! ディレクトリへの読み書き(作る・中身を並べる・在るかを問う)はこの型のメソッドが持つ。中身を別のディレクトリへコピーする操作は `ディレクトリの中身のコピー` が、基準からの相対を求める操作は `相対ディレクトリパス` と `相対ファイルパス` が持つ。どれもコピー元とコピー先・基準と対象の2つの絶対パスを対等に扱い、この型へメソッドを足すとディレクトリを使う操作のたびにこの型が育つためである。生の `Path` を外へ出すのは `外部の道具へ渡すパス` の1つだけである。
//! `AsRef<Path>` と `Deref<Target = Path>` を実装しないのは、実装するとどこからでも `Path::join` でパスを組み立てられるためである。

#[path = "絶対ディレクトリパスdef/ビルドの出力先の探し方.rs"]
mod ビルドの出力先の探し方;
#[path = "絶対ディレクトリパスdef/ルートの作り方.rs"]
mod ルートの作り方;

use std::ffi::OsStr;
use std::fmt;
use std::path::{Path, PathBuf};

use super::ディレクトリの中の項目def::ディレクトリの中の項目;
use super::相対ディレクトリパスdef::相対ディレクトリパス;
use super::相対ファイルパスdef::相対ファイルパス;
use super::相対ファイルパスの雛形def::相対ファイルパスの雛形;
use super::絶対ファイルパスdef::絶対ファイルパス;
use super::絶対ファイルパスの雛形def::絶対ファイルパスの雛形;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct 絶対ディレクトリパス(PathBuf);

impl 絶対ディレクトリパス {
    // @contract 注意: 渡すパスは絶対パスでなければならない。呼ぶのは、ルートの作り方と、相対パスを繋ぐメソッドと、中身を並べるメソッドと、中身をコピーする操作だけである。
    pub(crate) fn from絶対のパス(パス: PathBuf) -> Self {
        Self(パス)
    }

    #[must_use]
    pub fn 相対ディレクトリパスを繋ぐ(&self, 相対: &相対ディレクトリパス) -> Self {
        Self(self.相対を繋いだパス(相対))
    }

    pub fn 相対ファイルパスを繋ぐ(&self, 相対: &相対ファイルパス) -> 絶対ファイルパス {
        let mut パス = self.相対を繋いだパス(相対.ディレクトリ());
        パス.push(相対.名前().文字列());
        絶対ファイルパス::from絶対のパス(パス)
    }

    /// @explain このディレクトリへ相対ファイルパスの雛形を繋いだ、鍵を入れてファイルを決める雛形。
    pub fn 相対ファイルパスの雛形を繋ぐ(&self, 相対: &相対ファイルパスの雛形) -> 絶対ファイルパスの雛形 {
        let ディレクトリ = Self(self.相対を繋いだパス(相対.ディレクトリ()));
        絶対ファイルパスの雛形::fromディレクトリと雛形(ディレクトリ, 相対.雛形())
    }

    fn 相対を繋いだパス(&self, 相対: &相対ディレクトリパス) -> PathBuf {
        let mut パス = self.0.clone();
        for 名前 in 相対.ディレクトリ名list() {
            パス.push(名前.文字列());
        }
        パス
    }

    /// @explain このディレクトリの1つ上のディレクトリ。ルートそのもの(ドライブの直下など)なら無い。
    pub fn 親のディレクトリ(&self) -> Option<Self> {
        self.0.parent().map(|親| Self(親.to_path_buf()))
    }

    /// @explain @purpose 人へ見せるための、親を除いたディレクトリの名前の表記。ルートそのもの(ドライブの直下など)なら全体の表記を返す。ディレクトリの名前をそのまま識別子に使うフォルダー(建物1件ごとのディレクトリなど)が、中身を並べた項目から識別子を読むために使う。
    pub fn 名前の表記(&self) -> String {
        self.0.file_name().map_or_else(|| self.0.display().to_string(), |名前| 名前.to_string_lossy().into_owned())
    }

    pub(crate) fn 直下のパス(&self, 名前: impl AsRef<OsStr>) -> PathBuf {
        let 名前: &OsStr = 名前.as_ref();
        self.0.join(名前)
    }

    // @explain OS の表記のままの名前。文字列へ置き換えないので、文字列で表せない名前の成分も同じ名前のまま別の場所へ移せる。ルートそのものは名前を持たないので無い。
    pub(crate) fn osの表記のままの名前(&self) -> Option<&OsStr> {
        self.0.file_name()
    }

    /// @explain このディレクトリと、無ければその親のディレクトリを作る。
    pub fn try_ディレクトリを作る(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.0)
    }

    /// @explain このディレクトリを中身ごと消す。無ければ何もしない。
    pub fn try_中身ごと消す(&self) -> std::io::Result<()> {
        match std::fs::remove_dir_all(&self.0) {
            Err(エラー) if エラー.kind() == std::io::ErrorKind::NotFound => Ok(()),
            結果 => 結果,
        }
    }

    /// @explain 直下の項目を、ディレクトリを先に、それぞれパスの順に並べる。
    pub fn try_中身を並べる(&self) -> std::io::Result<Vec<ディレクトリの中の項目>> {
        let mut 項目 = Vec::new();
        for 入口 in std::fs::read_dir(&self.0)? {
            let 入口 = 入口?;
            項目.push(ディレクトリの中の項目::fromパスと種類(入口.path(), 入口.file_type()?.is_dir()));
        }
        項目.sort();
        Ok(項目)
    }

    /// @explain @purpose 直下の項目のうち、判定が真を返すものを消す。ディレクトリは中身ごと消す。このディレクトリが無ければ何もしない。
    /// 生成物フォルダーを現行の対象だけに保つ清掃が呼ぶ。消すかを名前の文字列でなく項目(絶対パス)で判定させるのは、残すファイルを宣言したパスで渡せば、名前の複製を宣言の外へ作らずに済むためである。
    pub fn try_直下の項目のうち次を消す(&self, 消すか: impl Fn(&ディレクトリの中の項目) -> bool) -> std::io::Result<()> {
        if !self.在るか() {
            return Ok(());
        }
        for 項目 in self.try_中身を並べる()? {
            if !消すか(&項目) {
                continue;
            }
            match 項目 {
                ディレクトリの中の項目::ディレクトリ(子) => 子.try_中身ごと消す()?,
                ディレクトリの中の項目::ファイル(ファイル) => ファイル.try_消す()?,
            }
        }
        Ok(())
    }

    pub fn 在るか(&self) -> bool {
        self.0.is_dir()
    }

    /// @explain @contract @see 標準ライブラリや外部のクレートへ生のパスを渡すためのパス。
    ///
    /// 注意: パスを組み立てるために使ってはならない。使ってよいのは、`Path` しか受け取らない外部の道具(標準ライブラリ・外部のクレート・別のプロセスの引数)へ渡す1か所だけである(`_doc/設計/パスの宣言.md`)。
    pub fn 外部の道具へ渡すパス(&self) -> &Path {
        &self.0
    }
}

impl fmt::Display for 絶対ディレクトリパス {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "{}", self.0.display())
    }
}
