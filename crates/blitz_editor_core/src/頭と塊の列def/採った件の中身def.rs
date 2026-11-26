//! 容れ物を前から読むあいだに、採った件の塊と、最後に採った件の目録で作った頭と塊の列を持つ型。件を採るかを決める識別子の確認と、採った後の頭と塊の列の取り出しを受け持つ。
//! 読むあいだは前に採った件の塊を全部持つので、持つ塊は最大でファイルの大きさである。目録が指さない塊(自動保存のファイルの、詰め直す前の古い塊)は、取り出すときに捨てる。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断4」の「読み方」。

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::{塊のバイト列, 塊の識別子, 容れ物のreadError, 識別子の付いた塊, 頭と塊の列};

// 本体を読み切って確かめの値が合った件の中身。識別子の確認はまだ済んでいない。
pub(super) struct 読んだ件 {
    pub(super) 新しい塊list: Vec<(塊の識別子, Vec<u8>)>, // 塊の表の順の、新しい塊の識別子とバイト列
    pub(super) 頭: Vec<u8>,
    pub(super) 目録の識別子list: Vec<塊の識別子>, // 頭と塊の列の並び順
}

// 採った件の塊と、最後に採った件の目録で作った頭と塊の列。
#[derive(Default)]
pub(super) struct 採った件の中身 {
    塊map: HashMap<塊の識別子, Arc<塊のバイト列>>, // 採った件の全部の新しい塊
    最後の列: Option<頭と塊の列>,                  // 1件も採っていなければ None
}

impl 採った件の中身 {
    // 件の新しい塊の識別子が、前に採った件にも同じ件の中にも無く、目録の識別子がどれも前に採った件かこの件の新しい塊にあれば、件を採って真を返す。採らなければ何も変えずに偽を返す。
    pub(super) fn try_件を採る(&mut self, 件: 読んだ件) -> bool {
        let mut 件の新しい識別子 = HashSet::new();
        let 新しい識別子が重ならない = 件.新しい塊list.iter().all(|(識別子, _)| !self.塊map.contains_key(識別子) && 件の新しい識別子.insert(*識別子));
        if !新しい識別子が重ならない {
            return false;
        }
        let 目録の塊がどれもある = 件.目録の識別子list.iter().all(|識別子| self.塊map.contains_key(識別子) || 件の新しい識別子.contains(識別子));
        if !目録の塊がどれもある {
            return false;
        }
        for (識別子, バイト列) in 件.新しい塊list {
            self.塊map.insert(識別子, Arc::new(塊のバイト列::fromバイト列(バイト列)));
        }
        let 塊list = 件
            .目録の識別子list
            .iter()
            .filter_map(|識別子| self.塊map.get(識別子).map(|バイト列| 識別子の付いた塊::from識別子と共有するバイト列(*識別子, Arc::clone(バイト列))))
            .collect();
        self.最後の列 = Some(頭と塊の列::from頭と塊list(件.頭, 塊list));
        true
    }

    // 最後に採った件の目録で作った頭と塊の列。目録が指さない塊はここで捨てる。1件も採っていなければ、`採れる件が無い` で断る。
    pub(super) fn into頭と塊の列(self) -> Result<頭と塊の列, 容れ物のreadError> {
        self.最後の列.ok_or(容れ物のreadError::採れる件が無い)
    }
}
