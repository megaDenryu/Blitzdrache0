//! @explain パスのクエリの対応: グラフの実行器が1本のパスの前後へ書いたタイムスタンプのクエリの組が、どのパスのものかを表す値。
//! 実行器が積むときに作り、GPU計測がフェンス待ちの後にこの対応でクエリの組を読み、パス名ごとの標本にする。

/// @explain パスのクエリの対応とは、パス名と、そのパスが前後に書いたクエリの組(開始と終了の2つ)の開始添字の対のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct パスのクエリの対応 {
    パス名: &'static str,
    クエリの組の開始添字: u32, // 終了のクエリはこの次の添字に書く
}

impl パスのクエリの対応 {
    pub(crate) fn new(パス名: &'static str, クエリの組の開始添字: u32) -> Self {
        Self { パス名, クエリの組の開始添字 }
    }

    pub(crate) fn パス名(&self) -> &'static str {
        self.パス名
    }

    pub(crate) fn クエリの組の開始添字(&self) -> u32 {
        self.クエリの組の開始添字
    }
}
