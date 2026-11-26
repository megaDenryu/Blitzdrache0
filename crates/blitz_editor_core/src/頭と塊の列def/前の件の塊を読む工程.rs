//! 目録が指す前の件の塊を、位置の小さい順に塊ごとの配列へ読む。ファイルでは 64 KiB 以下のすき間も先読みの範囲に入れ、同じバッファで読み捨てる。

use std::collections::HashMap;

use super::ファイル内の範囲def::ファイル内の範囲;
use super::塊の位置def::塊の位置;
use super::容れ物の読み元def::{件の読み込みの中断, 容れ物の読み元};
use super::範囲の読み手def::範囲の読み手;
use crate::{塊の識別子, 識別子の付いた塊};

const まとめて読むすき間の最大バイト数: u64 = 64 * 1024;
const 読み込みバッファの最大バイト数: usize = 64 * 1024;

pub(super) fn try_read前の件の塊<読み元の型: 容れ物の読み元>(
    読み元: &mut 読み元の型,
    mut 塊の位置list: Vec<塊の位置>,
) -> Result<HashMap<塊の識別子, 識別子の付いた塊>, 件の読み込みの中断<読み元の型::入出力Error>> {
    塊の位置list.sort_unstable_by_key(|塊| (塊.範囲().先頭(), 塊.範囲().終わり()));
    let mut 残りの塊の位置list = 塊の位置list.as_slice();
    let mut 塊map = HashMap::new();
    塊map.try_reserve(塊の位置list.len())?;
    let mut 読み手 = 範囲の読み手::new(読み元, ファイル内の範囲::fromファイルの長さ(0), 読み込みバッファの最大バイト数);
    while let Some((最初の塊, 後ろの塊の位置list)) = 残りの塊の位置list.split_first() {
        let mut 終わり = 最初の塊.範囲().終わり();
        let 続く塊の数 = 後ろの塊の位置list
            .iter()
            .take_while(|塊| {
                let 範囲 = 塊.範囲();
                if 範囲.先頭().saturating_sub(終わり) > まとめて読むすき間の最大バイト数 {
                    return false;
                }
                終わり = 範囲.終わり();
                true
            })
            .count();
        let (一緒に読む塊の位置list, 次) = 残りの塊の位置list.split_at(1 + 続く塊の数);
        let 範囲 = ファイル内の範囲::try_from先頭と終わり(最初の塊.範囲().先頭(), 終わり).ok_or(件の読み込みの中断::内容不備)?;
        読み手.範囲を替える(範囲);
        for 塊 in 一緒に読む塊の位置list {
            let すき間 = 塊.範囲().先頭().checked_sub(読み手.次の位置()).ok_or(件の読み込みの中断::内容不備)?;
            読み手.try_読み捨てる(すき間)?;
            let バイト列 = 読み手.try_readバイト列(塊.範囲().長さ())?;
            塊map.insert(塊.識別子(), 識別子の付いた塊::from識別子とバイト列(塊.識別子(), バイト列));
        }
        残りの塊の位置list = 次;
    }
    Ok(塊map)
}
