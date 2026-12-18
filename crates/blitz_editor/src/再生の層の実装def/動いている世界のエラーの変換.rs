//! @explain From のトレイト実装を分け、feature の下の世界の失敗を、feature に依らない描画エラーの原因へ包む。

use crate::エディターの描画エラーdef::{エディターの描画Error, 動いている世界の失敗の原因};
use blitz_running_world::動いている世界Error;

impl From<動いている世界Error> for エディターの描画Error {
    fn from(原因: 動いている世界Error) -> Self {
        Self::動いている世界が失敗した(動いている世界の失敗の原因::from原因(Box::new(原因)))
    }
}
