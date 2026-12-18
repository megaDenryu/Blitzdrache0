//! @purpose 位置と変位の回帰テストの準備。担当するのは、ワールドの位置と変位をメートルの値から作ることである。

use crate::{メートル, ワールド, 位置, 変位};

impl 位置<ワールド> {
    pub(crate) fn fromメートルの値(x: f32, y: f32, z: f32) -> Self {
        Self::new(メートル::new(x), メートル::new(y), メートル::new(z))
    }
}

impl 変位<ワールド> {
    pub(crate) fn fromメートルの値(x: f32, y: f32, z: f32) -> Self {
        Self::from成分(メートル::new(x), メートル::new(y), メートル::new(z))
    }
}
