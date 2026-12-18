//! @explain @contract 植生の焼きの検査が共通して使う材料。リポジトリの植生の原型を指すカタログと、焼く個体数・原型の頂点数を持つ。
//! 前提: `cargo xtask gen-source-assets`で生成済みのassets/vegetation_world/ を読む。

use crate::{コンパイル時カタログ, 世界に置くソース, 宣言したソース};
use blitz_engine::アセットID;

pub(crate) const 個体数: usize = 64;
pub(crate) const 原型の頂点数: usize = 24;

pub(crate) fn calcカタログ() -> (コンパイル時カタログ, アセットID) {
    let Ok(id) = アセットID::try_new("vegetation_chunk") else {
        panic!("検証用アセットIDを生成できなかった");
    };
    let mut カタログ = コンパイル時カタログ::default();
    カタログ.登録する(id.clone(), crate::テストツール::テストディレクトリtest準備::リポジトリの宣言したソース(宣言したソース::世界に置く(世界に置くソース::植生の原型)));
    (カタログ, id)
}
