//! 世界ごとの起動時の基準値。1行が1つの世界であり、`試験の世界::一覧`の順に、`レンダラーの生成に渡す見え方の値`の7つの欄・影の一辺解像度・
//! 距離区分の分け方を確定した後のライティングの指紋を並べる。
//!
//! 注意: この表は、見え方の描画入力の組み立てを作り直す前のコードで試験を走らせて書き出された表をそのまま貼ったものであり、作り直しの前後で値を比べる基準であるため、貼った後は、親のモジュールの注意が定める条件のときだけ取り直す。

use super::起動時の欄の数;

#[rustfmt::skip]
pub(super) const 基準値: [[u64; 起動時の欄の数]; 6] = [
    [0x59b5a586ca0dadca, 0xa4957abb57efc0d3, 0x28730ec091d83567, 0xe67689cc20d066cc, 0x77d2de336cb32b58, 0x9b41483e9e932a3f, 0x07d57bf7e1f24539, 0xac3465060c988f0b, 0x6013d686b590685d], // 地形の世界
    [0x6d6e865006371c89, 0xa4957abb57efc0d3, 0x28730ec091d83567, 0xe67689cc20d066cc, 0x77d2de336cb32b58, 0xbcf987863560ccf4, 0x07d57bf7e1f24539, 0xac3465060c988f0b, 0x01cca49002ebdf8a], // 大規模世界
    [0x506c304dd16bbf3f, 0xb3928eb04ef1749b, 0xed0b6c7b17aaabf4, 0xe119fef7f5a199a9, 0x473ca792ccb004a9, 0xbcf987863560ccf4, 0x07d57bf7e1f24539, 0xac3465060c988f0b, 0xc7aa5397f861ca85], // 空の無い世界
    [0x506c304dd16bbf3f, 0xb3928eb04ef1749b, 0xed0b6c7b17aaabf4, 0xe119fef7f5a199a9, 0x473ca792ccb004a9, 0xbcf987863560ccf4, 0x07d57bf7e1f24539, 0xac3465060c988f0b, 0x5eb55553a7396056], // 植生の検収世界
    [0x506c304dd16bbf3f, 0xb3928eb04ef1749b, 0xed0b6c7b17aaabf4, 0xe119fef7f5a199a9, 0x473ca792ccb004a9, 0xbcf987863560ccf4, 0x07d57bf7e1f24539, 0xac3465060c988f0b, 0xcd6dd002f1a6f034], // 両視錐台外の群の検収世界
    [0xf3fca3ed0fed7fb3, 0xa4957abb57efc0d3, 0xed0b6c7b17aaabf4, 0xe67689cc20d066cc, 0x473ca792ccb004a9, 0xbcf987863560ccf4, 0x07d57bf7e1f24539, 0xac3465060c988f0b, 0x505b87ced5872f84], // 間接照明の検収世界
];
