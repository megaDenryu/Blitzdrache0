//! @explain 人物定義のファイル: 人物定義の道具が開いて編集して保存する、編集ファイル。人物定義と、最上位に書かれていた区切りの順(知らない区切りを含む)を持つ。

use blitz_design::{MModelState, M不変Data};
use blitz_editor_core::{保存できるファイル, 保存の内容};

use crate::保存の形def::書かれた区切りList;
use crate::{人物定義, 人物定義のreadError, 人物定義の書き換え, 知らない区切り, 読んだ人物定義};

/// @explain @contract @see 人物定義のファイルとは、人物定義の道具が開いて編集して保存する、1人1ファイルの編集ファイルのことである。
/// 人物定義のほかに、ファイルの最上位に書かれていた区切りの順を持つ。定義していない区切り(`見た目` など)は、書かれた文字のまま持ち、保存で元の位置へ1文字も変えずに書き戻す。
/// 保存の形は説明書の見本と同じで、AI が見本を真似て書いたファイルを開いて保存しても、直した所以外の差分が出ない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 人物定義のファイル {
    定義: 人物定義,
    書かれた区切りlist: 書かれた区切りList,
}

impl M不変Data for 人物定義のファイル {}
impl MModelState for 人物定義のファイル {}

impl 人物定義のファイル {
    /// @explain 人物定義から作る。定義した区切りを全部、定義した順に書く。新しく作る人物のファイルが使う。
    pub fn from定義(定義: 人物定義) -> Self {
        Self {
            定義,
            書かれた区切りlist: 書かれた区切りList::fromすべての定義した区切り(),
        }
    }

    pub fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, 人物定義のreadError> {
        let (定義, 書かれた区切りlist) = 読んだ人物定義::try_parseバイト列(バイト列)?.into定義と書かれた区切りlist();
        Ok(Self { 定義, 書かれた区切りlist })
    }

    pub fn 定義(&self) -> &人物定義 {
        &self.定義
    }

    /// @explain 知らない区切りを、ファイルの最上位に書かれた順に返す。画面に中身を見せるために使う。
    pub fn iter知らない区切り(&self) -> impl Iterator<Item = &知らない区切り> {
        self.書かれた区切りlist.iter知らない区切り()
    }

    // @explain @contract @coupled 書き換えを適用したファイルと、前へ戻す逆の書き換えを返す。人物定義を複製せず、自分の定義を書き換えへ渡す。適用した後の定義に中身ができた区切りが、書かれていなかったときは、定義した順の位置へ足す。知らない区切りと、区切りの順は変わらない。前提は `人物定義の書き換え::apply人物定義` と同じである。
    pub(crate) fn apply書き換え(self, 書き換え: 人物定義の書き換え) -> (Self, 人物定義の書き換え) {
        let (適用した後の定義, 逆の書き換え) = 書き換え.apply人物定義(self.定義);
        let 書かれた区切りlist = self.書かれた区切りlist.with中身ができた区切りを足した(&適用した後の定義);
        (
            Self {
                定義: 適用した後の定義, 書かれた区切りlist
            },
            逆の書き換え,
        )
    }
}

impl 保存できるファイル for 人物定義のファイル {
    type 保存の内容のreadError = 人物定義のreadError;
    type 使い回す符号化結果 = ();

    fn to保存の内容(&self) -> 保存の内容 {
        self.書かれた区切りlist.to保存の内容(&self.定義)
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, 人物定義のreadError> {
        Self::try_parseバイト列(内容.バイト列())
    }
}
