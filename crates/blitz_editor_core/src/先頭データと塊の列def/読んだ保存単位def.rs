//! @explain @contract CRC-32 が合った候補の本体と、先に読んだ塊の位置から、先頭データと、目録が指す塊の列を組む。前の保存単位から読むのは、候補の目録が指す塊である。
//! 読めた範囲の終わりが読み込み元の長さより前なら、その後ろのバイトを捨てたことを、容れ物の読み込み結果を作るときに決める。読み込み元の長さと読めた範囲の終わりを両方知るのは、読み込み元を受け取るこの工程だけである。

use std::collections::{HashMap, HashSet};

use super::保存単位のread_error::保存単位のreadError;
use super::保存単位の構造の列def::保存単位の候補;
use super::前の保存単位の塊を読む::try_read前の保存単位の塊;
use super::容れ物の読み込み元def::容れ物の読み込み元;
use crate::{先頭データと塊の列, 塊の識別子, 容れ物の読み込み結果, 識別子の付いた塊};

// @explain 候補の本体を読み切り、CRC-32 を確認した値。
pub(super) struct 読んだ保存単位 {
    新しい塊map: HashMap<塊の識別子, 識別子の付いた塊>,
    先頭データ: Vec<u8>,
    目録の識別子list: Vec<塊の識別子>,
}

impl 読んだ保存単位 {
    pub(super) fn from本体(新しい塊map: HashMap<塊の識別子, 識別子の付いた塊>, 先頭データ: Vec<u8>, 目録の識別子list: Vec<塊の識別子>) -> Self {
        Self {
            新しい塊map, 先頭データ, 目録の識別子list
        }
    }

    pub(super) fn try_into容れ物の読み込み結果<読み込み元の型: 容れ物の読み込み元>(
        self,
        読み込み元: &mut 読み込み元の型,
        候補: &保存単位の候補<'_>,
    ) -> Result<容れ物の読み込み結果, 保存単位のreadError<読み込み元の型::入出力Error>> {
        let Self {
            新しい塊map, 先頭データ, 目録の識別子list
        } = self;
        let mut 前の保存単位の識別子set = HashSet::new();
        let mut 前の保存単位の塊の位置list = Vec::new();
        for &識別子 in &目録の識別子list {
            if 新しい塊map.contains_key(&識別子) || 前の保存単位の識別子set.contains(&識別子) {
                continue;
            }
            let 位置 = 候補.前の保存単位の塊の位置(識別子).ok_or(保存単位のreadError::内容破損)?;
            前の保存単位の識別子set.try_reserve(1)?;
            前の保存単位の塊の位置list.try_reserve(1)?;
            前の保存単位の識別子set.insert(識別子);
            前の保存単位の塊の位置list.push(位置);
        }

        let 前の保存単位の塊map = try_read前の保存単位の塊(読み込み元, 前の保存単位の塊の位置list)?;
        let mut 塊list = Vec::new();
        塊list.try_reserve_exact(目録の識別子list.len())?;
        for 識別子 in 目録の識別子list {
            let 塊 = 新しい塊map.get(&識別子).or_else(|| 前の保存単位の塊map.get(&識別子)).ok_or(保存単位のreadError::内容破損)?;
            塊list.push(塊.clone());
        }
        let 書き込み済み情報 = 候補.try_to書き込み済み情報(読み込み元.最終更新時刻())?;
        Ok(容れ物の読み込み結果::from先頭データと塊の列と書き込み済み情報と読み込み元の長さ(
            先頭データと塊の列::from先頭データと塊list(先頭データ, 塊list),
            書き込み済み情報,
            読み込み元.長さ(),
        ))
    }
}
