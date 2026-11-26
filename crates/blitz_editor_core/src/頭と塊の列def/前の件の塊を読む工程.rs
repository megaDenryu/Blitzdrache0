//! 目録が指す前の件の塊を、位置の小さい順に読む。64 KiB 以下のすき間は同じ読み込みに含め、塊を取り出すときに捨てる。

use std::collections::HashMap;
use std::ops::Range;

use super::容れ物の読み元def::{件の読みの中断, 容れ物の読み元};
use crate::{塊の識別子, 識別子の付いた塊};

const 一緒に読むすき間の上限: u64 = 64 * 1024;

pub(super) fn try_read前の件の塊<元: 容れ物の読み元>(
    読み元: &mut 元,
    mut 塊の位置list: Vec<(塊の識別子, &Range<u64>)>,
) -> Result<HashMap<塊の識別子, 識別子の付いた塊>, 件の読みの中断<元::入出力Error>> {
    塊の位置list.sort_unstable_by_key(|(_, 範囲)| (範囲.start, 範囲.end));
    let mut 残り = 塊の位置list.as_slice();
    let mut 塊map = HashMap::new();
    while let Some((&(最初の識別子, 最初の範囲), 後ろ)) = 残り.split_first() {
        let mut 終わり = 最初の範囲.end;
        let 続く塊の数 = 後ろ
            .iter()
            .take_while(|(_, 範囲)| {
                if 範囲.start.saturating_sub(終わり) > 一緒に読むすき間の上限 {
                    return false;
                }
                終わり = 範囲.end;
                true
            })
            .count();
        let (一緒に読む塊, 次) = 残り.split_at(1 + 続く塊の数);
        let 読んだ = 読み元.try_範囲を読む(最初の範囲.start..終わり)?;
        if 続く塊の数 == 0 {
            塊map.insert(最初の識別子, 識別子の付いた塊::from識別子とバイト列(最初の識別子, 読んだ));
        } else {
            for &(識別子, 範囲) in 一緒に読む塊 {
                let 先頭 = usize::try_from(範囲.start - 最初の範囲.start).map_err(|_| 件の読みの中断::採らない)?;
                let 終わり = usize::try_from(範囲.end - 最初の範囲.start).map_err(|_| 件の読みの中断::採らない)?;
                let バイト列 = 読んだ.get(先頭..終わり).ok_or(件の読みの中断::採らない)?.to_vec();
                塊map.insert(識別子, 識別子の付いた塊::from識別子とバイト列(識別子, バイト列));
            }
        }
        残り = 次;
    }
    Ok(塊map)
}
