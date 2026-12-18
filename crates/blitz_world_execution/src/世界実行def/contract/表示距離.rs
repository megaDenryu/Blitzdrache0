//! @explain 表示距離の指示: 世界実行が描画機会ごとに決めた、エンジンのカメラへの指示。

use blitz_math::メートル;

/// @contract 遊ばない起動ではカメラを触らない。
#[derive(Clone)]
pub enum 表示距離の指示 {
    カメラを触らない,
    表示距離を書き換える(メートル),
}

impl blitz_design::M不変Data for 表示距離の指示 {}
