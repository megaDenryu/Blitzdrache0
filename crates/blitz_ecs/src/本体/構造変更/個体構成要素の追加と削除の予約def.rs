//! 型ごとの予約は、追加と削除を積んだ順で持ち、2つ目の追加の検査と、積んだ命令を置き場へ当てることと、取消しを所有する。

use std::collections::HashSet;

use super::個体構成要素の追加と削除の命令def::個体構成要素の追加と削除の命令;
use super::{構造変更の予約Error, 構造変更の反映の結果};
use crate::{ゲーム世界の実行時個体ID, 個体の生存状態, 個体構成要素, 個体構成要素置き場, 生存台帳};

/// 型Tの追加と削除を、反映まで積んだ順で保持する予約。
pub struct 個体構成要素の追加と削除の予約<T: 個体構成要素> {
    命令list: Vec<個体構成要素の追加と削除の命令<T>>,
    追加を積んだ個体set: HashSet<ゲーム世界の実行時個体ID>,
}

impl<T: 個体構成要素> Default for 個体構成要素の追加と削除の予約<T> {
    fn default() -> Self {
        Self {
            命令list: Vec::new(),
            追加を積んだ個体set: HashSet::new(),
        }
    }
}

impl<T: 個体構成要素> 個体構成要素の追加と削除の予約<T> {
    /// 何も積んでいない予約を作る。
    pub fn new() -> Self {
        Self::default()
    }

    /// 現在の置き場と同じ列の追加を見て、同じ個体の同じ型への2つ目を拒む。
    pub fn try_追加を予約する(&mut self, 置き場: &個体構成要素置き場<T>, 個体: ゲーム世界の実行時個体ID, 値: T) -> Result<(), 構造変更の予約Error> {
        let 型の名前 = std::any::type_name::<T>();
        if 置き場.find値(個体).is_some() {
            return Err(構造変更の予約Error::置き場が既に同じ型を持っている { 個体, 型の名前 });
        }
        if !self.追加を積んだ個体set.insert(個体) {
            return Err(構造変更の予約Error::同じ列に既に追加が積まれている { 個体, 型の名前 });
        }
        self.命令list.push(個体構成要素の追加と削除の命令::追加 { 個体, 値 });
        Ok(())
    }

    /// 削除を積む。不在や失効した個体への削除は反映が捨てて数える。
    pub fn 削除を予約する(&mut self, 個体: ゲーム世界の実行時個体ID) {
        self.命令list.push(個体構成要素の追加と削除の命令::削除(個体));
    }

    /// 全命令と追加を積んだ個体の集まりを取り消す。予約は再利用できる。
    pub fn 積んだ命令を取り消す(&mut self) {
        self.命令list.clear();
        self.追加を積んだ個体set.clear();
    }

    /// 積んである追加と削除の合計件数。
    pub fn 積んだ命令の件数(&self) -> usize {
        self.命令list.len()
    }

    pub(super) fn apply積んだ命令を置き場へ(&mut self, 生存台帳: &生存台帳, 置き場: &mut 個体構成要素置き場<T>, 結果: &mut 構造変更の反映の結果) {
        for 命令 in self.命令list.drain(..) {
            match 命令 {
                個体構成要素の追加と削除の命令::追加 { 個体, 値 } => {
                    if 生存台帳.個体の生存状態(個体) != 個体の生存状態::生存 {
                        結果.捨てたものを数える();
                        continue;
                    }
                    assert!(置き場.try_追加する(個体, 値).is_ok(), "反映の追加が拒まれた(予約の検査が2つ目の追加を止める)");
                    結果.追加を数える();
                }
                個体構成要素の追加と削除の命令::削除(個体) => {
                    if 生存台帳.個体の生存状態(個体) == 個体の生存状態::生存 && 置き場.値を取り除く(個体).is_some() {
                        結果.削除を数える();
                    } else {
                        結果.捨てたものを数える();
                    }
                }
            }
        }
        self.追加を積んだ個体set.clear();
    }
}

impl<T: 個体構成要素> Drop for 個体構成要素の追加と削除の予約<T> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.命令list.is_empty(), "反映も取消しも通っていない個体構成要素の追加と削除の予約を捨てた");
    }
}
