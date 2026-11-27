//! 根の表。

use std::collections::HashMap;

use super::{器官の採番, 場面の配置Error, 後から付ける部品, 根の茎の定義, 茎の名前, 配置した茎, 配置の基準};
use crate::幾何::{幅と高さ, 曲線の上の最寄りの位置};

/// 根の表とは、場面を配置するあいだ、配置した根の茎・根ごとの配置の基準・名前から根を引く表を持つもののことである。後から付ける部品の付け先を探すために使い、配置が終わると根の茎の列だけを取り出す。
#[derive(Debug)]
pub(super) struct 根の表<'a> {
    根List: Vec<配置した茎>,
    配置の基準List: Vec<配置の基準>,
    名前の番号: HashMap<&'a 茎の名前, usize>,
}

impl<'a> 根の表<'a> {
    /// 空の表を作る。
    pub(super) fn new() -> Self {
        Self {
            根List: Vec::new(),
            配置の基準List: Vec::new(),
            名前の番号: HashMap::new(),
        }
    }

    /// 根の茎を配置して表へ足す。同じ名前の根の茎が後から来たら、名前はそちらを指す(JS の `Map.set` と同じ)。
    pub(super) fn 根を置く(&mut self, 定義: &'a 根の茎の定義, 基準: 配置の基準, 採番: &mut 器官の採番) {
        let 根 = 配置した茎::from根の定義(定義, &基準, 採番);
        if let Some(名前) = 定義.茎().名前() {
            self.名前の番号.insert(名前, self.根List.len());
        }
        self.根List.push(根);
        self.配置の基準List.push(基準);
    }

    /// 付け先の根の茎の全体(子の茎は含めない)から、目標の点にいちばん近い位置を探して付ける。距離が同じなら先に書かれた付け先を選ぶ。
    pub(super) fn try_最寄りの茎へ付ける(&mut self, 部品: &後から付ける部品, 幅と高さ: 幅と高さ, 採番: &mut 器官の採番) -> Result<(), 場面の配置Error> {
        let 目標 = 部品.中身().calc目標().calc画素の点(幅と高さ);
        let mut 最良: Option<(usize, 曲線の上の最寄りの位置)> = None;
        for 名前 in 部品.付け先List() {
            let 番号 = *self.名前の番号.get(名前).ok_or_else(|| 場面の配置Error::付け先の茎が無い(名前.clone()))?;
            let 位置 = self.根List[番号].曲線().find最寄りの位置(目標);
            let 更新する = match 最良 {
                None => true,
                Some((_, 今の最良)) => 位置.距離() < 今の最良.距離(),
            };
            if 更新する {
                最良 = Some((番号, 位置));
            }
        }
        let (番号, 位置) = 最良.ok_or(場面の配置Error::付け先が空)?;
        let 基準 = self.配置の基準List[番号];
        self.根List[番号].後から付ける(部品.中身(), 位置.位置(), &基準, 採番);
        Ok(())
    }

    /// 配置した根の茎の列を取り出す。
    pub(super) fn into根List(self) -> Vec<配置した茎> {
        self.根List
    }
}
