//! 参照比較の題材: 布XPBD参照比較の行(題材)から採る値。刻みと反復の条件と、拘束の構成(距離・目標・曲げ)を持つ。

pub(in super::super) struct 参照比較の題材 {
    pub(in super::super) 刻み数: u32,
    pub(in super::super) 刻み幅の秒: f64,
    pub(in super::super) 反復回数: u32,
    pub(in super::super) コンプライアンス: f64,
    pub(in super::super) 色の数: u32,
    pub(in super::super) 目標拘束の数: u32,
    pub(in super::super) 曲げ拘束の数: u32,
    pub(in super::super) 曲げの色の数: u32,
    pub(in super::super) 曲げのコンプライアンス: f64,
}
