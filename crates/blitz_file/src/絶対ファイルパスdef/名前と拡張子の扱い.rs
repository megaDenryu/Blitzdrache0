//! @explain @purpose @contract @coupled 名前と拡張子の扱い: 絶対ファイルパスの、入っているディレクトリと名前と拡張子を読み、拡張子を足したファイルと除いたファイルを作るメソッド。
//!
//! 外から渡されたファイル(ダイアログで選ばれた保存先・起動引数の基準名)は、宣言した名前を持たないため、名前を見るのと拡張子を補うのをこの型のメソッドで行う。
//! 前提: 絶対ファイルパスは作る時点でファイルの名前と親のディレクトリを持つことを確認し終えている(外から渡されたファイルの作り方・相対パスを繋ぐメソッド・雛形・中身を並べるメソッド)。

use std::ffi::{OsStr, OsString};

use super::super::ファイル名def::ファイル名;
use super::super::名前を作れない理由def::名前の生成Error;
use super::super::拡張子def::拡張子;
use super::super::絶対ディレクトリパスdef::絶対ディレクトリパス;
use super::絶対ファイルパス;

impl 絶対ファイルパス {
    /// @explain @contract @coupled このファイルが入っているディレクトリ。
    ///
    /// 注意: 親のディレクトリを持たない絶対ファイルパスは作られない(前提)。到達したら作る関連関数の検査の漏れである。
    pub fn 親のディレクトリ(&self) -> 絶対ディレクトリパス {
        match self.0.parent() {
            Some(親) => 絶対ディレクトリパス::from絶対のパス(親.to_path_buf()),
            None => panic!("絶対ファイルパス {} が親のディレクトリを持たない", self.0.display()),
        }
    }

    pub fn 名前の表記(&self) -> String {
        self.0.file_name().map_or_else(|| self.0.display().to_string(), |名前| 名前.to_string_lossy().into_owned())
    }

    // @explain OS の表記のままの名前。文字列へ置き換えないので、文字列で表せない名前の成分も同じ名前のまま別の場所へ移せる。名前を持たないパスなら無い。
    pub(crate) fn osの表記のままの名前(&self) -> Option<&OsStr> {
        self.0.file_name()
    }

    /// @explain ディレクトリを除いたファイルの名前。OS がファイルの名前に許しても `ファイル名` の規則を破る名前なら、作れない理由を返す。
    pub fn try_toファイル名(&self) -> Result<ファイル名, 名前の生成Error> {
        ファイル名::try_new(self.名前の表記())
    }

    /// @explain ファイルの名前の最後の点より後ろがこの拡張子か。
    pub fn この拡張子を持つか(&self, 期待する拡張子: 拡張子) -> bool {
        self.0.extension().is_some_and(|今の拡張子| 今の拡張子 == 期待する拡張子.文字列())
    }

    /// @explain @contract ファイルの名前の後ろへ点と拡張子を足したファイル。別の拡張子が付いていても置き換えず、後ろへ足す。
    ///
    /// 注意: 足した名前を再検査しないのは、`拡張子` が空でなく、区切り文字・点・制御文字・使えない記号を含まず、空白で終わらないことを作る時点で検査済みだからである。点を挟んで後ろへ足すので、足した名前は元の名前が持つ字の規則を新たに破らない。
    #[must_use]
    pub fn 拡張子を足したファイル(&self, 足す拡張子: 拡張子) -> Self {
        let mut パス = OsString::from(self.0.as_os_str());
        パス.push(".");
        パス.push(足す拡張子.文字列());
        Self::from絶対のパス(パス.into())
    }

    /// @explain ファイルの名前から最後の点と拡張子を除いたファイル。拡張子が無ければ同じファイルである。
    #[must_use]
    pub fn 拡張子を除いたファイル(&self) -> Self {
        Self::from絶対のパス(self.0.with_extension(""))
    }
}
