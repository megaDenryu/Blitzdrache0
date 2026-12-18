//! @explain @purpose @contract 展開器: カタログを保持し、組み立て手順から部品ごとの配置表を作る型。
//!
//! カタログをコンストラクタで受け取って保持するのは、展開のたびに呼び出し側へカタログを持参させないためである。
//! 展開器が在るということはカタログが在るということであり、その組で1つの道具になる。
//!
//! **この計算は純粋である。** glTFもファイルも時刻も乱数の外部の源も触らない。同じ手順と同じ根の配置からは
//! 常に同じ配置表が出る。Blenderもウインドウも起動せずに単体テストできる。

use blitz_engine::個体配置;

use crate::joint::{接合点, 接合点名};
use crate::mating::接合;

use super::super::part::{部品ID, 部品カタログ, 部品定義};
use super::error::組み立て手順の展開Error;
use super::instruction::{接合の指示, 組み立て手順};
use super::rule::組み立て規則;
use super::生成の種def::生成の種;
use super::置いた部品def::置いた部品List;
use super::部品ごとの配置表::部品ごとの配置List;

pub struct 展開器 {
    カタログ: 部品カタログ,
}

impl 展開器 {
    pub fn fromカタログ(カタログ: 部品カタログ) -> Self {
        Self { カタログ }
    }

    /// @explain @contract 根を置いてから、指示を順に実行する。1件でも組めなければ、どの指示で止まったかを添えて型付きエラーで返す。
    pub fn try_手順を展開する(&self, 手順: &組み立て手順, 根の配置: 個体配置) -> Result<部品ごとの配置List, 組み立て手順の展開Error> {
        self.try_find部品(手順.根の部品())?;
        let mut 置いた部品list = 置いた部品List::from根(手順.根の部品().clone(), 根の配置);
        for (添字, 指示) in 手順.指示一覧().iter().enumerate() {
            let 子の配置 = self.try_calc指示1件の配置(&置いた部品list, 添字, 指示)?;
            置いた部品list.部品を1件置く(指示.子の部品.clone(), 子の配置);
        }
        Ok(置いた部品list.into配置表())
    }

    /// @explain @contract @purpose 規則と種から手順を生んでから展開する。**同じ種と同じ規則からは常に同じ配置表が出る。**
    /// 規則を手順へ写してから展開するのは、生まれた手順をそのまま検査でき、規則が増えても展開の側が変わらないためである。
    pub fn try_規則から展開する(&self, 規則: &組み立て規則, 種: 生成の種, 根の配置: 個体配置) -> Result<部品ごとの配置List, 組み立て手順の展開Error> {
        self.try_手順を展開する(&規則.calc組み立て手順(種), 根の配置)
    }

    fn try_calc指示1件の配置(&self, 置いた部品list: &置いた部品List, 添字: usize, 指示: &接合の指示) -> Result<個体配置, 組み立て手順の展開Error> {
        let 親 = 置いた部品list.find置いた部品(指示.親).ok_or(組み立て手順の展開Error::親がまだ置かれていない {
            指示の添字: 添字,
            親の番号: 指示.親.番号(),
            置いた件数: 置いた部品list.置いた件数(),
        })?;
        let 親の接合点 = self.try_find接合点(親.識別子(), &指示.親の接合点)?;
        let 子の接合点 = self.try_find接合点(&指示.子の部品, &指示.子の接合点)?;
        let 接合 = 接合::try_new(&親.配置(), 親の接合点, 子の接合点, 指示.面上の位置, 指示.法線方向のずらし).map_err(|誤り| 組み立て手順の展開Error::接合を組めない { 指示の添字: 添字, 誤り })?;
        Ok(接合.子の配置())
    }

    fn try_find部品(&self, 識別子: &部品ID) -> Result<&部品定義, 組み立て手順の展開Error> {
        self.カタログ.find部品(識別子).ok_or_else(|| 組み立て手順の展開Error::部品がカタログに無い { 部品の識別子: 識別子.clone() })
    }

    fn try_find接合点(&self, 識別子: &部品ID, 名前: &接合点名) -> Result<&接合点, 組み立て手順の展開Error> {
        self.try_find部品(識別子)?.find接合点(名前).ok_or_else(|| 組み立て手順の展開Error::接合点が部品に無い {
            部品の識別子: 識別子.clone(),
            接合点の名前: 名前.clone(),
        })
    }
}
