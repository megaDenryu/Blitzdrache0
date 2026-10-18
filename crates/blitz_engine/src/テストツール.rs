//! blitz_engineの回帰テストの置き場。
//!
//! 変わらない境界として宣言したクレートの中の項目:
//! - `visibility::可視パス集合def::可視パス集合`: ビットの割り当てが描画のパスの添字と一致する。
//! - `地形詳細段の選択::relaxation::隣接差を緩和する`: 緩和した結果の隣接差が1以下であり、細かい側の段を変えない。
//! - 実行時形式の符号化(`asset::実行時形式::scene::bytes` の `書込先`・`読取位置`、`scene::要素の書き込み` の各書き込み関数と `版ごとの要素の書き方`、`scene::描画形状のタグ` の定数、`scene::複数材質の本体::try_マルチマテリアル本体を書く`、`catalog::bytes` の `安定id順に並べる`・`try_項目本体を書く`): 実行時形式の数値・文字列・要素の符号化の規則を変えない。
//! - `自動露出::calc相対輝度`・`添字の重み付き総和::足す`(自動露出の集計): 輝度の式とビンの境界の丸めの向きを変えず、重み付き総和は足す順に依らず同じ整数になる。

#[path = "テストツール/インスタンス群test準備.rs"]
pub(crate) mod インスタンス群test準備;
#[path = "テストツール/カタログの旧版移行test準備.rs"]
pub(crate) mod カタログの旧版移行test準備;
#[path = "テストツール/スキンtest準備.rs"]
pub(crate) mod スキンtest準備;
#[path = "テストツール/ストリーミングのチャンク世界test準備.rs"]
pub(crate) mod ストリーミングのチャンク世界test準備;
#[path = "テストツール/ストリーミング調停の動かし方test準備.rs"]
pub(crate) mod ストリーミング調停の動かし方test準備;
#[path = "テストツール/チャンク格子test準備.rs"]
pub(crate) mod チャンク格子test準備;
#[path = "テストツール/チャンク目録test準備.rs"]
pub(crate) mod チャンク目録test準備;
#[path = "テストツール/テクスチャ格納形式test準備.rs"]
pub(crate) mod テクスチャ格納形式test準備;
#[path = "テストツール/一つだけ替えた大気媒体の物理定数の作成test準備.rs"]
pub(crate) mod 一つだけ替えた大気媒体の物理定数の作成test準備;
#[path = "テストツール/世界への問い合わせtest準備.rs"]
pub(crate) mod 世界への問い合わせtest準備;
#[path = "テストツール/個体詳細段の選択test準備.rs"]
pub(crate) mod 個体詳細段の選択test準備;
#[path = "テストツール/値を替えた成分test準備.rs"]
pub(crate) mod 値を替えた成分test準備;
#[path = "テストツール/光空間直方体test準備.rs"]
pub(crate) mod 光空間直方体test準備;
#[path = "テストツール/出現領域の許容test準備.rs"]
pub(crate) mod 出現領域の許容test準備;
#[path = "テストツール/可視判定test準備.rs"]
pub(crate) mod 可視判定test準備;
#[path = "テストツール/可視判定の選別test準備.rs"]
pub(crate) mod 可視判定の選別test準備;
#[path = "テストツール/固定経路test準備.rs"]
pub(crate) mod 固定経路test準備;
#[path = "テストツール/地形詳細段の選択test準備.rs"]
pub(crate) mod 地形詳細段の選択test準備;
#[path = "テストツール/地表の層の重ね合わせtest準備.rs"]
pub(crate) mod 地表の層の重ね合わせtest準備;
#[path = "テストツール/天空状態test準備.rs"]
pub(crate) mod 天空状態test準備;
#[path = "テストツール/太陽天頂区間test準備.rs"]
pub(crate) mod 太陽天頂区間test準備;
#[path = "テストツール/契約.rs"]
pub(crate) mod 契約;
#[path = "テストツール/実行時シーンの複数材質のバイト位置test準備.rs"]
pub(crate) mod 実行時シーンの複数材質のバイト位置test準備;
#[path = "テストツール/平行投影の視野test準備.rs"]
pub(crate) mod 平行投影の視野test準備;
#[path = "テストツール/往復.rs"]
pub(crate) mod 往復;
#[path = "テストツール/明るさの圧縮test準備.rs"]
pub(crate) mod 明るさの圧縮test準備;
#[path = "テストツール/時間適応test準備.rs"]
pub(crate) mod 時間適応test準備;
#[path = "テストツール/決定性.rs"]
pub(crate) mod 決定性;
#[path = "テストツール/仕様.rs"]
mod 仕様;
#[path = "テストツール/法則.rs"]
pub(crate) mod 法則;
#[path = "テストツール/画素内ずらしの列test準備.rs"]
pub(crate) mod 画素内ずらしの列test準備;
#[path = "テストツール/目標補正段の導出test準備.rs"]
pub(crate) mod 目標補正段の導出test準備;
#[path = "テストツール/空中遠近キーtest準備.rs"]
pub(crate) mod 空中遠近キーtest準備;
#[path = "テストツール/自動露出test準備.rs"]
pub(crate) mod 自動露出test準備;
#[path = "テストツール/誤差の最大test準備.rs"]
pub(crate) mod 誤差の最大test準備;
#[path = "テストツール/輝度の重み付けtest準備.rs"]
pub(crate) mod 輝度の重み付けtest準備;
#[path = "テストツール/近傍の色の範囲test準備.rs"]
pub(crate) mod 近傍の色の範囲test準備;
#[path = "テストツール/静的物理形状test準備.rs"]
pub(crate) mod 静的物理形状test準備;
#[path = "テストツール/静的物理形状の問い合わせtest準備.rs"]
pub(crate) mod 静的物理形状の問い合わせtest準備;
#[path = "テストツール/静的物理形状の空間索引test準備.rs"]
pub(crate) mod 静的物理形状の空間索引test準備;
#[path = "テストツール/静的物理形状を持つシーンtest準備.rs"]
pub(crate) mod 静的物理形状を持つシーンtest準備;
#[path = "テストツール/高さ場の問い合わせtest準備.rs"]
pub(crate) mod 高さ場の問い合わせtest準備;
#[path = "テストツール/プリミティブ描画項目test準備.rs"]
pub(crate) mod プリミティブ描画項目test準備;
#[path = "テストツール/一材質のシーンtest準備.rs"]
pub(crate) mod 一材質のシーンtest準備;
#[path = "テストツール/二材質のシーンtest準備.rs"]
pub(crate) mod 二材質のシーンtest準備;
