//! ファイルの大きさと最終更新時刻: 絶対ファイルパスが中身を読まずに1回の問い合わせで読んだ、ファイルのバイト数と最後に書き換えた時刻の組。
//!
//! 2つを1つの値にするのは、どちらもファイルシステムの同じ問い合わせ(`std::fs::metadata`)で得られ、両方を読む使い手(計測の由来の書き出し)が問い合わせを2回しないためである。

use std::time::SystemTime;

/// ファイルのバイト数と最後に書き換えた時刻。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ファイルの大きさと最終更新時刻 {
    バイト数: u64,
    最終更新時刻: SystemTime,
}

impl ファイルの大きさと最終更新時刻 {
    // 前提: 渡す属性は、絶対ファイルパスがファイルシステムへ問い合わせて得たものである。
    pub(crate) fn try_fromファイルシステムの属性(属性: &std::fs::Metadata) -> std::io::Result<Self> {
        Ok(Self {
            バイト数: 属性.len(),
            最終更新時刻: 属性.modified()?,
        })
    }

    /// ファイルのバイト数。
    pub fn バイト数(&self) -> u64 {
        self.バイト数
    }

    /// ファイルを最後に書き換えた時刻。
    pub fn 最終更新時刻(&self) -> SystemTime {
        self.最終更新時刻
    }
}
