//! 版1で焼かれたカタログが最新版のメタデータへ変換されて読めることの検査。版1の書き出しは検査だけが持つため、材料もここで作る。

#![allow(clippy::unwrap_used)]

use super::super::super::{try_実行時アセットを格納する, アセット形式版, 実行時アセットKind};
use crate::asset::実行時形式::try_実行時形式からカタログを読む;
use crate::asset::{アセットID, ファイルに書くカタログ};

#[test]
fn 版1のカタログを個体数0として最新版へ変換して読む() {
    let 内容 = super::write::カタログ内容を書く(&ファイルに書くカタログ::from試験の植生チャンク1件の個体数(64)).unwrap();
    let バイト列 = try_実行時アセットを格納する(アセット形式版::V1, 実行時アセットKind::カタログ, &内容).unwrap();
    let 読み取り = try_実行時形式からカタログを読む(&バイト列).unwrap();
    let id = アセットID::try_new("vegetation_chunk").unwrap();
    assert_eq!(読み取り.項目を参照する(&id).unwrap().メタデータ().個体数, 0);
}
