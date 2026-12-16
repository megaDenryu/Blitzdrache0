//! プロジェクトの表が読み直されるまで共有する内容。履歴、書き手、編集ファイルの番号は作らない。
//! 失敗は開く操作と分ける。予告の失敗で利用者の編集を拒んではならない。

use std::any::Any;
use std::collections::{BTreeMap, BTreeSet};

use crate::{アセットの識別子, アセットの識別子で開くError, ファイルの種類, ファイルの追加Error, プロジェクトフォルダーの下の保存先, 開いている編集ファイルの識別子};
use blitz_design::{MValueObject, M不変Data};

/// 描画アセットの版とは、編集の今の内容か、一覧を読み直した世代と保存したアセットの組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 描画アセットの版 {
    /// 更新番号を戻さない編集中のファイル。
    編集中(開いている編集ファイルの識別子, u64),
    /// アセットの表を読み直すまで変わらない保存内容。
    保存した内容(アセットの識別子, u64),
}
impl M不変Data for 描画アセットの版 {}
impl MValueObject for 描画アセットの版 {}

impl 描画アセットの版 {
    /// 編集中の画像の差し替えなど、編集の履歴と結ぶ必要があるときだけ読む。
    pub fn 編集中のファイル(self) -> Option<開いている編集ファイルの識別子> {
        match self {
            Self::編集中(ファイル, _) => Some(ファイル),
            Self::保存した内容(..) => None,
        }
    }
}

pub(crate) struct 読んだアセット {
    中身: Box<dyn Any + Send>,
    pub(crate) 参照先: BTreeSet<アセットの識別子>,
}

impl 読んだアセット {
    pub(crate) fn try_read<種類: ファイルの種類>(種類: &種類, 識別子: アセットの識別子, 保存先: プロジェクトフォルダーの下の保存先) -> Result<Self, アセットの識別子で開くError> {
        let 読んだ = 保存先
            .保存先()
            .try_read保存先から読んだファイル::<種類::編集ファイル>()
            .map_err(ファイルの追加Error::from編集ファイルを開くerror)
            .map_err(アセットの識別子で開くError::開けない)?;
        let 中身 = 読んだ.ファイルと使い回す符号化結果.intoファイル();
        if 種類.編集ファイルのアセットの識別子(&中身) != Some(識別子) {
            return Err(アセットの識別子で開くError::表と中身が食い違う {
                相対パス: 保存先.相対パス().clone()
            });
        }
        Ok(Self {
            参照先: 種類.参照先のアセットの識別子set(&中身),
            中身: Box::new(中身),
        })
    }

    pub(crate) fn find中身<中身: 'static>(&self) -> Option<&中身> {
        self.中身.downcast_ref()
    }
}

#[derive(Default)]
pub(crate) struct 描画アセットの控え {
    pub(crate) 世代: u64,
    pub(crate) 読み込みmap: BTreeMap<アセットの識別子, Result<読んだアセット, アセットの識別子で開くError>>,
}

/// 読み込みmap は世代を替えるときだけ空にする。同じ世代では結果(失敗を含む)を足すだけなので、
/// 中身を列挙せずに、描くために使える保存内容が替わったかを比べられる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 描画の控えの版 {
    世代: u64,
    読んだ数: usize,
}
impl M不変Data for 描画の控えの版 {}
impl MValueObject for 描画の控えの版 {}

impl 描画アセットの控え {
    pub(crate) fn 版(&self) -> 描画の控えの版 {
        描画の控えの版 {
            世代: self.世代,
            読んだ数: self.読み込みmap.len(),
        }
    }

    pub(crate) fn 一覧を読み直した(&mut self) {
        self.読み込みmap.clear();
        self.世代 = self.世代.wrapping_add(1);
    }
}
