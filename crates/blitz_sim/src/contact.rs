//! 剛体力学層のうち接触(判断1の`contact/`)。接触物性と混合則(判断15)・接触拘束の2つのバッチとその生成(判断11)・
//! 非貫通の片側XPBD位置拘束(判断12の`non_penetration/`)・静止摩擦の位置拘束(判断13の`static_friction/`)・
//! 速度段階の反発と動摩擦(判断14の`velocity_stage/`)・接触の履歴(判断16の`history/`)を持つ。
//! `blitz_collision` の接触点集合を読むのはこのモジュールだけである。
//! 公開面は`blitz_app`のコンポジションルートが組み立てと登録に使う型だけであり、拘束・履歴・錨・行の型は`contact`の中に留める(判断23)。
//! 接触島(判断17の`island/`)・休止(判断18の`rest/`)・粗い選別(判断11の`broad_phase/`)・細分の工程(判断19の`pipeline/`)もここが持つ。
//! 場面を進めて判断13と判断14の定量の基準を測るのは`scene/`の試験専用の材料である。
//! 参照: `_doc/設計/剛体の状態と接触.md`「判断11: 接触拘束は接触点集合から細分ごとに生成する一時のバッチであり、参加者の組ごとに別のバッチを持ち、座標系の写しは剛体の側が行う」
#[path = "contact/batch_builder.rs"]
mod batch_builder;
#[path = "contact/batch_builder_push.rs"]
mod batch_builder_push;
#[cfg(test)]
#[path = "contact/batch_generation_order_tests.rs"]
mod batch_generation_order_tests;
#[cfg(test)]
#[path = "contact/batch_generation_static_tests.rs"]
mod batch_generation_static_tests;
#[cfg(test)]
#[path = "contact/batch_generation_tests.rs"]
mod batch_generation_tests;
#[path = "contact/剛体と剛体の接触拘束def.rs"]
mod 剛体と剛体の接触拘束def;
#[path = "contact/剛体と剛体の接触拘束の引数def.rs"]
mod 剛体と剛体の接触拘束の引数def;
#[path = "contact/剛体と静的世界の接触拘束def.rs"]
mod 剛体と静的世界の接触拘束def;
#[path = "contact/剛体と静的世界の接触拘束の引数def.rs"]
mod 剛体と静的世界の接触拘束の引数def;
#[path = "contact/粗い選別.rs"]
mod 粗い選別;
#[path = "contact/contact_batches.rs"]
mod contact_batches;
#[cfg(test)]
#[path = "contact/接触点集合test準備.rs"]
mod 接触点集合test準備;
#[path = "contact/接触の射影の行.rs"]
mod 接触の射影の行;
#[path = "contact/接触物性def.rs"]
mod 接触物性def;
#[path = "contact/接触物性の上限.rs"]
mod 接触物性の上限;
#[cfg(test)]
#[path = "contact/接触test準備.rs"]
mod 接触test準備;
#[path = "contact/接触の閾値.rs"]
mod 接触の閾値;
#[cfg(test)]
#[path = "contact/接触の閾値tests.rs"]
mod 接触の閾値tests;
#[path = "contact/接触に参加する剛体def.rs"]
mod 接触に参加する剛体def;
#[path = "contact/接触の特徴の識別def.rs"]
mod 接触の特徴の識別def;
#[path = "contact/摩擦係数def.rs"]
mod 摩擦係数def;
#[path = "contact/接触拘束の生成errordef.rs"]
mod 接触拘束の生成errordef;
#[path = "contact/接触生成の余白.rs"]
mod 接触生成の余白;
#[path = "contact/history.rs"]
mod history;
#[path = "contact/island.rs"]
mod island;
#[path = "contact/接触点集合の占める範囲def.rs"]
mod 接触点集合の占める範囲def;
#[cfg(test)]
#[path = "contact/余白の点の反力tests.rs"]
mod 余白の点の反力tests;
#[path = "contact/材質の識別子def.rs"]
mod 材質の識別子def;
#[path = "contact/材質の対def.rs"]
mod 材質の対def;
#[path = "contact/形の最小の厚みdef.rs"]
mod 形の最小の厚みdef;
#[path = "contact/混合則def.rs"]
mod 混合則def;
#[path = "contact/混合則の組み立てdef.rs"]
mod 混合則の組み立てdef;
#[cfg(test)]
#[path = "contact/混合則の組み立てtests.rs"]
mod 混合則の組み立てtests;
#[cfg(test)]
#[path = "contact/混合則tests.rs"]
mod 混合則tests;
#[path = "contact/非貫通.rs"]
mod 非貫通;
#[path = "contact/normal_tangential_system.rs"]
mod normal_tangential_system;
#[path = "contact/符号付き貫通量def.rs"]
mod 符号付き貫通量def;
#[path = "contact/pipeline.rs"]
mod pipeline;
#[path = "contact/接触物性の生成errordef.rs"]
mod 接触物性の生成errordef;
#[cfg(test)]
#[path = "contact/接触物性test準備.rs"]
mod 接触物性test準備;
#[path = "contact/衝突の問い合わせの基準原点def.rs"]
mod 衝突の問い合わせの基準原点def;
#[path = "contact/rest.rs"]
mod rest;
#[path = "contact/反発係数def.rs"]
mod 反発係数def;
#[cfg(test)]
#[path = "contact/scene.rs"]
mod scene;
#[path = "contact/接触を解く品質の設定def.rs"]
mod 接触を解く品質の設定def;
#[path = "contact/接触を解く品質の生成errordef.rs"]
mod 接触を解く品質の生成errordef;
#[cfg(test)]
#[path = "contact/接触を解く品質tests.rs"]
mod 接触を解く品質tests;
#[cfg(test)]
#[path = "contact/積み上げた箱test準備.rs"]
mod 積み上げた箱test準備;
#[path = "contact/静止摩擦.rs"]
mod 静止摩擦;
#[path = "contact/静的世界の接触相手def.rs"]
mod 静的世界の接触相手def;
#[path = "contact/静的世界の接触相手の識別子def.rs"]
mod 静的世界の接触相手の識別子def;
#[path = "contact/表面物性def.rs"]
mod 表面物性def;
#[path = "contact/symmetric_system.rs"]
mod symmetric_system;
#[path = "contact/速度段階.rs"]
mod 速度段階;

pub use 剛体と剛体の接触拘束def::剛体と剛体の接触拘束;
pub use 剛体と静的世界の接触拘束def::剛体と静的世界の接触拘束;
pub use 粗い選別::{try_剛体どうしの候補対を絞り込む, 剛体どうしの候補対};
pub use contact_batches::接触拘束の二つのバッチ;
pub use 接触物性def::接触物性;
pub use 接触の閾値::{
    try_休止と判定する連続静穏の細分の本数, 休止と判定する並進速度の閾値, 休止と判定する接触余白, 休止と判定する細分の本数の生成Error, 休止と判定する角速度の閾値, 休止と判定する連続静穏の時間, 反発を抑制する法線相対速度の閾値,
};
pub use 摩擦係数def::摩擦係数;
pub use 接触拘束の生成errordef::接触拘束の生成Error;
pub use history::{剛体と静的世界の接触の履歴, 剛体どうしの接触の履歴, 接触の併走の結果, 接触の対応付け, 接触の履歴, 接触の履歴の項目};
pub use island::{島の拘束の添字区間, 接触島, 接触島の一覧を構築する, 直前の細分の接触島List};
pub use 材質の識別子def::材質の識別子;
pub use 材質の対def::材質の対;
pub use 混合則def::混合則;
pub use 混合則の組み立てdef::混合則の組み立て;
pub use pipeline::{剛体の接触の一刻みの工程, 接触の品質と時間の構成値, 接触の工程Error, 接触の空間と世界, 接触の解法ソルバー, 接触履歴の保持};
pub use 接触物性の生成errordef::接触物性の生成Error;
pub use 反発係数def::反発係数;
pub use 接触を解く品質の設定def::接触を解く品質の設定;
pub use 接触を解く品質の生成errordef::接触を解く品質の生成Error;
pub use 静止摩擦::接触点集合の静止摩擦の仮の集計;
pub use 静的世界の接触相手def::静的世界の接触相手;
pub use 静的世界の接触相手の識別子def::静的世界の接触相手の識別子;
pub use 表面物性def::表面物性;
pub use 速度段階::{calc接触点の法線の相対速度, 接触の速度段階, 接触の速度段階の結果, 速度段階の参加点, 速度段階の接触点の条件};
