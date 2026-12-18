//! @explain @purpose ファイルの大きさと最終更新時刻とは、絶対ファイルパスまたは開いたファイルから、中身を読まずに1回の問い合わせで取得した、ファイルのバイト数と最後に書き換えた時刻の組のことである。
//!
//! 2つを1つの値にするのは、どちらもファイルシステムの同じ問い合わせ(`std::fs::metadata`)で得られ、両方を読む使い手(計測の由来の書き出し)が問い合わせを2回しないためである。

use std::time::SystemTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ファイルの大きさと最終更新時刻 {
    バイト数: u64,
    最終更新時刻: SystemTime,
}

impl ファイルの大きさと最終更新時刻 {
    // @contract 前提: 渡す属性は、絶対ファイルパスか開いたファイルが、ファイルシステムへ問い合わせて得たものである。
    pub(crate) fn try_fromファイルシステムの属性(属性: &std::fs::Metadata) -> std::io::Result<Self> {
        Ok(Self {
            バイト数: 属性.len(),
            最終更新時刻: 属性.modified()?,
        })
    }

    /// @explain @purpose 開いたファイルの、バイト数と最後に書き換えた時刻。パスでなく開いたファイルへ問い合わせるので、名前の置き換えで別のファイルに替わっていても、開いたファイルそのものの値を返す。
    pub fn try_from開いたファイル(ファイル: &std::fs::File) -> std::io::Result<Self> {
        Self::try_fromファイルシステムの属性(&ファイル.metadata()?)
    }

    pub fn バイト数(&self) -> u64 {
        self.バイト数
    }

    pub fn 最終更新時刻(&self) -> SystemTime {
        self.最終更新時刻
    }
}
