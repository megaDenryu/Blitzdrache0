#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UI入力の扱い {
    /// @explain UIへイベントを渡し、消費と再描画の要求を返す。
    渡す,
    /// @explain UIへイベントを渡さず、消費も再描画の要求もしない。
    渡さない,
}
