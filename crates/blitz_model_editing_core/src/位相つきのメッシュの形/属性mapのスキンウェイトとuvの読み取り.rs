//! @explain @purpose 属性mapのスキンウェイトとuvの読み取り: 属性Mapが持つスキンウェイトと UV の属性を、頂点の並び順の列と、面の角の並び順の列として読むメソッド群。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 属性の値と鍵の保持は `属性map.rs` が持ち、このファイルは、属性Mapから答え(スキンウェイトの列・UV の列)を返す読み取りだけを持つ。特別な属性の鍵(名前と領域の組)を呼び出し側が毎回組み立てず、この1か所へ寄せる。

use std::sync::Arc;

use super::属性Map;
use crate::{属性の値List, 属性の名前, 属性の鍵, 属性の領域, 要素の領域, 面の角のUV, 面の角のUVList, 頂点のスキンウェイト};

impl 属性Map {
    /// @explain スキンウェイトの属性を、頂点の並び順で参照する。スキンウェイトの属性が無ければ `None` を返す。
    pub fn スキンウェイトlist(&self) -> Option<&[頂点のスキンウェイト]> {
        self.値list(&属性の鍵::from名前と領域(属性の名前::スキンウェイト, 要素の領域::頂点)).and_then(属性の値List::スキンウェイトlist)
    }

    /// @explain UV の属性を、面の角の並び順で参照する。UV の属性が無ければ `None` を返す。
    pub fn uvlist(&self) -> Option<&[面の角のUV]> {
        self.値list(&属性の鍵::from名前と領域(属性の名前::UV, 属性の領域::面の角)).and_then(属性の値List::uvlist)
    }

    /// @explain @purpose UV の属性を、複製せずに共有して持つための `Arc` を借りて返す。UV の属性が無ければ `None` を返す。UV のパネルの控えが、層の結果と一緒に UV の列を持ち、読むたびに属性を探し直さないために使う。
    pub fn 共有しているuvlist(&self) -> Option<&Arc<面の角のUVList>> {
        self.値list(&属性の鍵::from名前と領域(属性の名前::UV, 属性の領域::面の角)).and_then(属性の値List::共有しているuvlist)
    }
}
