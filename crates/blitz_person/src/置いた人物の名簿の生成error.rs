//! @explain 置いた人物の名簿を作れなかったときの失敗。

use crate::人物の識別子;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 置いた人物の名簿の生成Error {
    #[error("人物の識別子が重なっている: {}", .識別子.文字列())]
    識別子が重なる {
        識別子: 人物の識別子,
    },
}
