//! @purpose @contract レンダーグラフ + リソースシステム。エンジン中核の型安全層。責務: Vulkan(ash) の unsafe を内部に封じ込め、上位層には安全な型を公開する。注意: 公開APIに ash の型（vk::* やハンドル）を露出してはならない。
pub mod atmosphere;
pub mod cascade;
mod error;
mod extent;
#[path = "gpuの名前def.rs"]
mod gpuの名前def;
#[path = "gpuメモリ統計.rs"]
mod gpuメモリ統計;
mod material;
mod numeric;
mod pbr_material;
mod renderer;
mod shader_bundle;
#[path = "uiテクスチャの補間def.rs"]
mod uiテクスチャの補間def;
#[path = "uiテクスチャ素材.rs"]
mod uiテクスチャ素材;
#[path = "uiテクスチャ識別子.rs"]
mod uiテクスチャ識別子;
#[path = "uiメッシュ.rs"]
mod uiメッシュ;
#[path = "ui切り取り枠.rs"]
mod ui切り取り枠;
#[path = "ui描画データ.rs"]
mod ui描画データ;
#[path = "ui頂点.rs"]
mod ui頂点;
mod vertex;
mod vulkan;
#[path = "vulkan失敗コード.rs"]
mod vulkan失敗コード;
#[path = "xpbdソルバーの計測.rs"]
pub mod xpbdソルバーの計測;
#[path = "クラスタ多光源.rs"]
pub mod クラスタ多光源;
#[path = "クリアカラーdef.rs"]
mod クリアカラーdef;
#[path = "コンピュートシェーダーdef.rs"]
mod コンピュートシェーダーdef;
#[path = "シェーダーの組.rs"]
mod シェーダーの組;
#[path = "スキンメッシュ素材def.rs"]
mod スキンメッシュ素材def;
#[path = "テクスチャ素材def.rs"]
mod テクスチャ素材def;
#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;
#[path = "ディスクリプタ索引上限def.rs"]
mod ディスクリプタ索引上限def;
#[path = "パス時間の分布.rs"]
pub mod パス時間の分布;
#[path = "フレーム描画入力def.rs"]
pub mod フレーム描画入力def;
#[path = "フレーム構成def.rs"]
mod フレーム構成def;
#[path = "フレーム照明入力.rs"]
mod フレーム照明入力;
#[path = "ライティング入力def.rs"]
mod ライティング入力def;
#[path = "使い回すuiメッシュdef.rs"]
mod 使い回すuiメッシュdef;
#[path = "可視個体の選別.rs"]
mod 可視個体の選別;
#[path = "地形の詳細段.rs"]
mod 地形の詳細段;
#[path = "大気のベイク済み画像の入力.rs"]
pub mod 大気のベイク済み画像の入力;
#[path = "大気のベイク済み画像の読み戻し.rs"]
pub mod 大気のベイク済み画像の読み戻し;
#[path = "実表示時刻計測.rs"]
mod 実表示時刻計測;
#[path = "局所可視性補正.rs"]
pub mod 局所可視性補正;
#[path = "布シェーダーdef.rs"]
mod 布シェーダーdef;
#[path = "布素材def.rs"]
pub mod 布素材def;
#[path = "描画シーン素材def.rs"]
mod 描画シーン素材def;
#[path = "描画対象素材def.rs"]
mod 描画対象素材def;
#[path = "描画束id.rs"]
mod 描画束id;
#[path = "描画結果def.rs"]
mod 描画結果def;
#[path = "描画視点def.rs"]
mod 描画視点def;
#[path = "提示の方式def.rs"]
mod 提示の方式def;
#[path = "映し方と描き方def.rs"]
mod 映し方と描き方def;
#[path = "時間再構成.rs"]
pub mod 時間再構成;
#[path = "材質資源表の要約def.rs"]
mod 材質資源表の要約def;
#[path = "検証カウンタdef.rs"]
mod 検証カウンタdef;
#[cfg(feature = "重ね描き")]
#[path = "残る線の集まりの番号def.rs"]
mod 残る線の集まりの番号def;
#[path = "点光源の影.rs"]
pub mod 点光源の影;
#[path = "積むパスの名前.rs"]
pub(crate) mod 積むパスの名前;
#[path = "立方体画像.rs"]
pub mod 立方体画像;
#[path = "粒子シェーダーdef.rs"]
mod 粒子シェーダーdef;
#[path = "粒子素材def.rs"]
mod 粒子素材def;
#[path = "編集する画像def.rs"]
mod 編集する画像def;
#[path = "自動露出.rs"]
pub mod 自動露出;
#[path = "要素が1つなら確保しないlist.rs"]
mod 要素が1つなら確保しないlist;
#[path = "詳細段のメッシュ.rs"]
mod 詳細段のメッシュ;
#[path = "読み戻し画像def.rs"]
mod 読み戻し画像def;
#[path = "遠方環境.rs"]
pub mod 遠方環境;
#[path = "間接照明.rs"]
pub mod 間接照明;
pub use error::{
    UIテクスチャの一部の書き換えError, ウインドウの描画先Error, レンダラーError, 多段の計算Error, 多段設定の生成Error, 布Error, 描き方の変更Error, 描画束の追加Error, 編集する画像の書き換えError, 視点ごとの描画資源Error, 重みの画像の書き換えError,
    頂点の書き換えError,
};
pub use extent::{ウインドウ寸法, シーンの中のカーソルの位置, シーンの描画寸法, シーンを描く場所, シーンを描く矩形, シーンを描く矩形の生成Error};
pub use extent::{
    シーンを描く矩形の置き換えError, 寸法を決めたシーンを描く場所, 提示の寸法, 提示画像の中のカーソルの位置, 提示画像の中の物理画素の位置, 正規化装置座標でのカーソルの位置
};
pub use gpuの名前def::GPUの名前;
pub use gpuメモリ統計::{GPUメモリ用途, GPUメモリ用途別確保量, GPUメモリ統計};
pub use material::{マテリアル素材, 地表の層の重ね合わせ素材};
pub use pbr_material::{マテリアル素材Error, 金属粗さPBR素材};
pub use renderer::{
    CPU区間時間, ウインドウのハンドルの元, ウインドウの描画先の番号, パス別描画発行, レンダラー, レンダラーの作り方, レンダラーの生成条件, 出どころを名指したレンダラー, 大気のベイク済み画像生成パス数の記録
};
pub use renderer::{UIだけを描くレンダラー, シーンの側, シーンを描く資源, シーン無し};
pub use renderer::{
    レンダラーの観測, 借りたUIテクスチャ, 借りたウインドウの描画先の表, 借りた編集する画像の登録簿, 借りた視点ごとの描画資源格納先, 描画の計測, 検収用注入レンダラー, 検収用読み戻しレンダラー
};
pub use renderer::{今のフレームの色の読み戻し, 動きベクトルの読み戻し, 圧縮前のHDRの読み戻し, 局所可視度の読み戻し, 最終深度の読み戻し, 読み戻す画像の種類};
pub use renderer::{描き方ごとの視点の数, 描画束と材質の世代, 暖機の状態, 残しておく3Dの絵を持つ視点の番号, 視点ごとの描画資源の作り方, 視点ごとの描画資源の番号};
pub use renderer::{描画発行内訳, 点光源の影の記録内訳, 積む側の計数, 空中遠近合成の有無, 簡単な描き方の有無, 詳細段ごとの個体数, 間接照明生成パス数の記録};
pub use shader_bundle::{シェーダー束, 大気のベイク済み画像のシェーダー, 空シェーダー, 簡単な描き方のシェーダー};
pub use uiテクスチャの補間def::{UIテクスチャの補間, 画素の補間};
pub use uiテクスチャ素材::{UIテクスチャの書き込み位置, UIテクスチャ素材, UIテクスチャ素材の生成Error};
pub use ui切り取り枠::UIシザー矩形px;
pub use vertex::頂点;
pub use vulkan::パス別gpu計測::{フレームのGPU時間の標本, フレームのGPU時間の読み出し, 共有のベイクの有無};
pub use vulkan失敗コード::Vulkan失敗コード;
pub use クリアカラーdef::{クリアカラー, クリアカラーの生成Error};
pub use シェーダーの組::{try_位置の不変装飾を付ける, シェーダー, シェーダーError, 位置の不変装飾Error};
pub use スキンメッシュ素材def::{スキンメッシュ素材, スキンメッシュ素材の生成Error, スキン頂点属性};
pub use テクスチャ素材def::{テクスチャ格納形式, テクスチャ用途, テクスチャ素材, テクスチャ素材の生成Error};
pub use フレーム描画入力def::{
    UIだけを描くメインでないウインドウ, ウインドウごとの入力, フレーム描画入力, メインでないウインドウの入力, 型を消した視点ごとの入力, 布の進める刻み数, 布フレーム入力, 空入力, 空入力の材料, 空入力の生成Error, 背景の色, 視点ごとの入力,
};
pub use フレーム構成def::{フレームの処理位置, フレーム構成, フレーム構成の生成Error, 深度プリパス方式};
pub use ライティング入力def::{ライティング入力, ライティング入力Error, 光強度, 光色, 影の落ち方};
pub use ライティング入力def::{局所光源列, 影入力, 影正射影範囲, 方向光入力, 点光源の可視性, 点光源入力, 環境光係数};
pub use 可視個体の選別::{パス別描画範囲, 可視ID列Error, 可視ID列を読むパス数, 可視パス};
pub use 可視個体の選別::{可視個体選択, 可視個体選択一覧, 段別描画範囲};
pub use 地形の詳細段::{地形詳細段, 地形詳細段選択};
pub use 実表示時刻計測::{実表示観測, 実表示計測状況, 実表示計測要求};
pub use 布素材def::{布の刻み幅, 布の自己衝突, 布定数, 布素材, 布素材の生成Error};
pub use 描画シーン素材def::{動く個体の宣言, 描画シーン素材, 重みの画像を書き換える描画対象の宣言, 頂点の原点からの距離の上限, 頂点を書き換える描画対象の宣言};
pub use 描画対象素材def::{個体変換列, 描画対象素材, 材質スロット素材, 材質スロット素材一覧};
pub use 描画束id::{
    描画対象の変換, 描画対象の添字, 描画束ID, 描画束の中の対象, 描画束の出どころID, 描画束の出どころの持ち主, 描画束の影の出し方, 描画束の番号の範囲, 視点が描かない描画束
};
pub use 描画結果def::{UIだけの描画の結果, フレームの描画の報告, 描画結果, 見送り理由, 視点の3Dの絵の結果};
pub use 描画視点def::{ビュー射影の組, 描画視点, 描画視点のカメラ, 材質の視線の向きの計算};
pub use 提示の方式def::提示の方式;
pub use 映し方と描き方def::{完全な描き方, 平行投影, 描き方, 描き方Kind, 映し方, 映し方Kind, 簡単な描き方, 透視投影};
pub use 映し方と描き方def::{完全な描き方が平行投影を受け取るか, 描き方と映し方の組の性質, 空の描き方Kind, 空の描き方の選択肢, 空を描く, 背景の色で塗る, 視点を受け取る};
pub use 映し方と描き方def::{完全な描き方の平行投影への対応, 対応していない, 対応している, 対応の有無, 平行投影への対応の宣言, 論理積};
pub use 映し方と描き方def::{完全な描き方の資源で描く描き方, 平行投影を受け取らない完全な描き方};
pub use 材質資源表の要約def::材質資源表の要約;
pub use 検証カウンタdef::{検証カウンタ, 検証層の状況};
pub use 粒子シェーダーdef::{粒子シェーダー, 粒子シェーダーError};
pub use 粒子素材def::{粒子素材, 粒子素材の生成Error};
pub use 編集する画像def::{編集する画像の中の位置, 編集する画像の区画, 編集する画像の区画の画素, 編集する画像の寸法, 編集する画像の縮小段, 編集する画像の識別子};
pub use 詳細段のメッシュ::{メッシュ素材, 詳細段メッシュ列};
pub use 読み戻し画像def::{HDR読み戻し画像, 動きベクトル読み戻し画像, 読み戻し結果};
pub use 読み戻し画像def::{局所可視度読み戻し画像, 深度読み戻し画像, 読み戻し画像};
// @purpose @explain エディター用の重ね描きの層の公開型。ゲームの実行ファイルへ入れないため、feature `重ね描き` を有効にしたときだけ公開する。
#[cfg(feature = "重ね描き")]
pub use {
    error::重ね描きError,
    フレーム描画入力def::{重ね描きで1フレームに描ける頂点の数, 重ね描きの深度の相対許容誤差, 重ね描きの線と面, 重ね描きの色, 重ね描きの頂点},
    残る線の集まりの番号def::残る線の集まりの番号,
};
pub use {
    uiテクスチャ識別子::UIテクスチャID,
    uiメッシュ::{UIメッシュ, UIメッシュの頂点とインデックス},
    ui描画データ::UI描画データ,
    ui頂点::UI頂点,
    使い回すuiメッシュdef::使い回すUIメッシュ,
};
pub use {
    コンピュートシェーダーdef::コンピュートシェーダー,
    ディスクリプタ索引上限def::ディスクリプタ索引上限,
    布シェーダーdef::{布の工程, 布の工程ごとの値, 布シェーダー},
};
