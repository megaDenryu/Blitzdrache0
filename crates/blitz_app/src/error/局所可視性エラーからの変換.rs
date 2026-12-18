//! @explain 局所可視性補正の検収で起きた描画側の失敗を、レンダラーの失敗として起動エラーへ変換する。

use super::起動Error;
use blitz_render::局所可視性補正::局所可視性Error;

impl From<局所可視性Error> for 起動Error {
    fn from(エラー: 局所可視性Error) -> Self {
        blitz_render::レンダラーError::from(エラー).into()
    }
}
