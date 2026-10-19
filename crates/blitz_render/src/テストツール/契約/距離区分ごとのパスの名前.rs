//! 多段影の距離区分ごとのパスの名前が、公開の前置きで始まる約束の検査。
//! 外れると、多段影を名前で見分ける側(`cargo xtask pass-order` とGPU計測の区間)が段を見落とす。

use crate::cascade::距離区分番号;
use crate::積むパスの名前::シャドウ距離区分の前置き;

#[test]
fn 距離区分ごとのパスの名前は前置きで始まる() {
    let 失敗一覧: Vec<String> = 距離区分番号::全距離区分()
        .into_iter()
        .map(|距離区分| 距離区分.シャドウパス名())
        .filter(|名前| !名前.starts_with(シャドウ距離区分の前置き))
        .map(|名前| format!("見本「{名前}」: 前置きで始まらない"))
        .collect();
    assert!(失敗一覧.is_empty(), "{}", 失敗一覧.join("\n"));
}
