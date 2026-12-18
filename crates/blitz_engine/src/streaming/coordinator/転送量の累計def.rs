//! @explain @purpose 運んだ量の累計(ディスク読込・GPU転送・GPU解除)への記録と参照を持つ係。他の工程は事象が起きた地点からここへ1件ずつ足す。
//! 累計を状態から導出できないため調停が保持するが、加算はここに閉じてu64超過を型付きエラーにする。

use crate::streaming::{coordinator_error::ストリーミング調停Error, ストリーミング転送量def::ストリーミング転送量};

pub(super) struct 転送量の累計 {
    転送量: ストリーミング転送量,
}

impl 転送量の累計 {
    pub(super) fn empty() -> Self {
        Self {
            転送量: ストリーミング転送量::default()
        }
    }

    /// @explain 起動からこのフレームまでに運んだ量の累計。
    pub(super) fn 転送量(&self) -> ストリーミング転送量 {
        self.転送量
    }

    pub(super) fn try_ディスク読込を記録する(&mut self, バイト数: u64) -> Result<(), ストリーミング調停Error> {
        self.転送量 = self.転送量.ディスク読込を足す(バイト数).ok_or(ストリーミング調停Error::転送量超過)?;
        Ok(())
    }

    pub(super) fn try_gpu転送を記録する(&mut self, バイト数: u64) -> Result<(), ストリーミング調停Error> {
        self.転送量 = self.転送量.gpu転送を足す(バイト数).ok_or(ストリーミング調停Error::転送量超過)?;
        Ok(())
    }

    pub(super) fn try_gpu解除を記録する(&mut self) -> Result<(), ストリーミング調停Error> {
        self.転送量 = self.転送量.gpu解除を足す().ok_or(ストリーミング調停Error::転送量超過)?;
        Ok(())
    }
}
