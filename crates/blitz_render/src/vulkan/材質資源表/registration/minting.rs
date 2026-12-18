//! @explain @purpose @contract @rejected 材質・テクスチャ・画像の安定IDの発番。触れるのは3つの連番と、画素の中身から画像IDを引く対応と、編集する画像の識別子から画像IDを引く対応だけである。
//!
//! 画像IDを画素の中身から決めるのは、これがテクスチャ台帳の重複除去が効く唯一の入口だからである。別々の材質が
//! 同じ画像を持つとき、番号を素直に増やすだけでは同じ画素を世代の中へ何枚も常駐させてしまう。
//! 突き合わせは中身の完全一致で行う。指紋の一致だけで同じ画像とみなすと、衝突した2枚が無言で入れ替わる。
//! そのため`指紋ごとの画像の候補map`は、同じ指紋に複数の中身が並ぶことを許す。
//! 編集する画像の識別子から画像IDへの対応は、その画像のGPUの資源を破棄したときに消す(`破棄した画像の対応を消す`)。消さないと、画像を外すたびに1件ずつ残り続ける。

use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, HashMap};
use std::hash::{Hash, Hasher};

use crate::テクスチャ素材def::テクスチャ素材;

use crate::vulkan::材質資源表::テクスチャid::テクスチャID;
use crate::vulkan::材質資源表::大域材質id::大域材質ID;
use crate::vulkan::材質資源表::画像id::画像ID;
use crate::編集する画像def::編集する画像の識別子;

pub(super) struct 安定IDの発番器 {
    次の材質番号: u64,
    次のテクスチャ番号: u64,
    次の画像番号: u64,
    指紋ごとの画像の候補map: HashMap<u64, Vec<(テクスチャ素材, 画像ID)>>, // 画素の指紋から、画像の中身と発番済み画像IDの対応
    編集する画像ごとの画像idmap: BTreeMap<編集する画像の識別子, 画像ID>,  // 同じ編集する画像を借りる材質どうしで1つのスロットを共有するための対応。GPUの画像を捨てるまで残す
}

impl 安定IDの発番器 {
    pub(super) fn new() -> Self {
        Self {
            次の材質番号: 0,
            次のテクスチャ番号: 0,
            次の画像番号: 0,
            指紋ごとの画像の候補map: HashMap::new(),
            編集する画像ごとの画像idmap: BTreeMap::new(),
        }
    }

    /// @explain @purpose @rejected 同じ編集する画像には同じ画像IDを返す。編集する画像は中身が変わるため、画素の中身では突き合わせず、識別子で突き合わせる。
    pub(super) fn 編集する画像の画像idを引き当てる(&mut self, 画像: 編集する画像の識別子) -> 画像ID {
        if let Some(画像id) = self.編集する画像ごとの画像idmap.get(&画像) {
            return *画像id;
        }
        let 画像id = self.重複を除かずに画像idを発番する();
        self.編集する画像ごとの画像idmap.insert(画像, 画像id);
        画像id
    }

    /// @contract @explain GPUの画像を破棄した編集する画像の対応を消す。前提: どの材質もその画像を借りていない。識別子は発行し直さないので、消した対応が再び引かれることは無い。
    pub(super) fn 破棄した画像の対応を消す(&mut self, 破棄した画像list: &[編集する画像の識別子]) {
        for 画像 in 破棄した画像list {
            self.編集する画像ごとの画像idmap.remove(画像);
        }
    }

    pub(super) fn 材質idを発番する(&mut self) -> 大域材質ID {
        let 番号 = self.次の材質番号;
        self.次の材質番号 = 番号.saturating_add(1);
        大域材質ID::new(番号)
    }

    pub(super) fn テクスチャidを発番する(&mut self) -> テクスチャID {
        let 番号 = self.次のテクスチャ番号;
        self.次のテクスチャ番号 = 番号.saturating_add(1);
        テクスチャID::new(番号)
    }

    /// @purpose @explain @rejected @contract 中身を突き合わせずに新しい画像IDを発番する。毎フレーム書き換える地表の層の重みが使う。中身が同じ別の材質と
    /// 1枚の画像を共有すると、書き換えがその材質の絵まで変えるためである。突き合わせの対応にも載せない。
    pub(super) fn 重複を除かずに画像idを発番する(&mut self) -> 画像ID {
        let 番号 = self.次の画像番号;
        self.次の画像番号 = 番号.saturating_add(1);
        画像ID::new(番号)
    }

    /// @explain 同じ画素と同じ用途の素材には同じ画像IDを返す。初めて見る中身にだけ新しい番号を発番する。
    pub(super) fn 画像idを引き当てる(&mut self, 素材: &テクスチャ素材) -> 画像ID {
        let 指紋 = calc指紋(素材);
        let 候補 = self.指紋ごとの画像の候補map.entry(指紋).or_default();
        if let Some((_, 画像id)) = 候補.iter().find(|(既知, _)| 既知 == 素材) {
            return *画像id;
        }
        let 番号 = self.次の画像番号;
        self.次の画像番号 = 番号.saturating_add(1);
        let 画像id = 画像ID::new(番号);
        候補.push((素材.clone(), 画像id));
        画像id
    }
}

fn calc指紋(素材: &テクスチャ素材) -> u64 {
    let mut 計算器 = DefaultHasher::new();
    素材.幅().hash(&mut 計算器);
    素材.高さ().hash(&mut 計算器);
    素材.用途().hash(&mut 計算器);
    素材.格納形式().hash(&mut 計算器);
    素材.段ごとのバイト列().hash(&mut 計算器);
    計算器.finish()
}
