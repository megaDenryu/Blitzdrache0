//! @explain @purpose 配置の種類ごとに大域の置き方を求め、入るチャンクごとにまとめる。範囲外の物も箱にした理由を利用者に知らせる。

use blitz_chunk_editing_core::配置情報::配置情報;
use blitz_chunk_editing_core::{チャンク座標, 世界のファイル, 動物の配置情報, 大域の置き方, 建物の配置情報, 配置情報のTransform, 配置情報の回転, 配置情報の大きさ};
use blitz_design::MEntity;
use blitz_math::{ローカル, 軸ごとの倍率};
use std::collections::BTreeMap;

use super::{合成する配置, 建物か動物の定義, 置いた建物か動物の識別子};

// @explain @contract 世界のファイルの全部の建物と動物を、入るチャンクごとの合成する配置の列にする。チャンクの中の順は、建物の区画の順の後に動物の区画の順である。
pub(super) fn calcチャンクごとの配置(世界: &世界のファイル, 入らない物list: &mut Vec<(置いた建物か動物の識別子, 建物か動物の定義)>) -> BTreeMap<チャンク座標, Vec<合成する配置>> {
    let 建物list = 世界.建物().iter範囲と建物list().flat_map(|(範囲, 建物list)| 建物list.配置list().iter().map(move |配置| 建物の配置情報::new(範囲, 配置)));
    let 格子 = 世界.高さの格子();
    let 建物 = 建物list.map(|物| (置いた建物か動物の識別子::建物(物.識別子().clone()), 建物か動物の定義::建物(物.定義の識別子()), to大域の置き方(物.描く置き方(格子))));
    let 動物 = 世界
        .動物()
        .配置list()
        .iter()
        .map(動物の配置情報::new)
        .map(|物| (置いた建物か動物の識別子::動物(物.識別子().clone()), 建物か動物の定義::動物(物.定義の識別子()), to大域の置き方(物.描く置き方(格子))));
    let mut map: BTreeMap<チャンク座標, Vec<合成する配置>> = BTreeMap::new();
    for (物, 定義, 置き方) in 建物.chain(動物) {
        let Some(中) = 置き方.and_then(|置き方| 置き方.try_toチャンクの中の置き方(世界.区画割り()).ok()) else {
            入らない物list.push((物, 定義));
            continue;
        };
        map.entry(中.チャンク()).or_default().push(合成する配置 {
            物, 定義, ローカル変換: 中.ローカル変換()
        });
    }
    map
}

// @explain @coupled 配置の Transform を、世界の木のコマンドと同じ大域の置き方にする。大きさを軸ごとの倍率にできなければ無い。
fn to大域の置き方<回転: 配置情報の回転, 大きさ: 配置情報の大きさ>(transform: 配置情報のTransform<回転, 大きさ>) -> Option<大域の置き方> {
    let 倍率 = 軸ごとの倍率::try_from_xyz配列(transform.大きさ().to軸ごとの大きさ().to倍率の配列()).ok()?;
    Some(大域の置き方::new(transform.位置(), transform.回転().toクォータニオン().as出力空間を付け替えた回転::<ローカル>(), 倍率))
}
