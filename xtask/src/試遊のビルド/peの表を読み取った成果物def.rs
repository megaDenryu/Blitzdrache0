//! @explain @purpose @contract PEの表を読み取った成果物: 組んだ成果物のファイル1つと、そのファイルから読んだ PE の表の組。
//!
//! ファイルと表は、取り込みの確認が誤りに載せるファイルを取り違えないよう、いつも一緒に持つ。共有DLLを取り込むかの確認と、取り込む標準ライブラリのDLLの選び方は、この型が持つ。

use blitz_file::絶対ファイルパス;

use super::取り込みの確認error::取り込みの確認Error;
use crate::peの表の読み取り::{DLLの名前, PEの取り込みの表, PEの表, 公開表の要約};
use crate::開発中のビルドのdllのファイル名::{共有DLLのファイル名, 標準ライブラリのDLLのファイル名の前置き};

pub(super) struct PEの表を読み取った成果物<'参照> {
    ファイル: &'参照 絶対ファイルパス,
    表: PEの表,
}

impl<'参照> PEの表を読み取った成果物<'参照> {
    /// @explain ファイルを読んで PE の表を解析する。
    pub(super) fn try_readファイルの表(ファイル: &'参照 絶対ファイルパス) -> Result<Self, 取り込みの確認Error> {
        let 表 = PEの表::try_readファイル(ファイル).map_err(|理由| 取り込みの確認Error::表を読めなかった { ファイル: ファイル.clone(), 理由 })?;
        Ok(Self { ファイル, 表 })
    }

    pub(super) fn ファイル(&self) -> &絶対ファイルパス {
        self.ファイル
    }

    fn 取り込みの表(&self) -> &PEの取り込みの表 {
        self.表.取り込みの表()
    }

    /// @explain @contract 共有DLLの公開表の要約。公開表が無ければ None である。
    pub(super) fn 公開表(&self) -> Option<公開表の要約> {
        self.表.公開表()
    }

    pub(super) fn check共有dllを取り込むこと(&self) -> Result<(), 取り込みの確認Error> {
        if self.取り込みの表().通常の取り込み().iter().any(|名前| 名前.大文字と小文字を区別せず等しいか(共有DLLのファイル名)) {
            Ok(())
        } else {
            Err(取り込みの確認Error::共有DLLを取り込まない {
                ファイル: self.ファイル.clone(),
                共有dllの名前: 共有DLLのファイル名,
            })
        }
    }

    /// @contract 通常の取り込みの表に出る標準ライブラリのDLLが、ちょうど1つのときだけ返す。
    pub(super) fn try_find標準ライブラリのdll(&self) -> Result<&DLLの名前, 取り込みの確認Error> {
        let 取り込みlist: Vec<&DLLの名前> = self
            .取り込みの表()
            .通常の取り込み()
            .iter()
            .filter(|名前| 名前.大文字と小文字を区別せず前置きで始まるか(標準ライブラリのDLLのファイル名の前置き))
            .collect();
        match 取り込みlist.as_slice() {
            [名前] => Ok(*名前),
            _ => Err(取り込みの確認Error::標準ライブラリのDLLが1つに決まらない {
                ファイル: self.ファイル.clone(),
                取り込みlist: 取り込みlist.into_iter().cloned().collect(),
            }),
        }
    }
}
