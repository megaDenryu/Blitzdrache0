#[derive(Debug, thiserror::Error)]
pub(crate) enum ランチャーError {
    #[error("ランチャーの保存先を求められない: {0}")]
    保存先を求められない(#[from] blitz_editor_core::ルートの生成Error),
    #[error("ランチャーのウインドウを作れない: {0}")]
    ウインドウを作れない(#[from] blitz_display::アプリのウインドウdef::アプリのウインドウError),
    #[error("ランチャーの描画に失敗した: {0}")]
    描画に失敗した(#[from] blitz_render::レンダラーError),
    #[error("ランチャーを1つにするロックを取れない: {0}")]
    ロックを取れない(std::io::Error),
    #[error("ランチャーの前に出す頼みの待ち受けを始められない: {0}")]
    待ち受けを始められない(#[from] crate::前に出す頼みの通信::前に出す頼みの待ち受けの開始errordef::前に出す頼みの待ち受けの開始Error),
    #[error("ランチャーの連絡先を書けない: {0}")]
    連絡先を書けない(#[from] super::ランチャーの連絡先def::ランチャーの連絡先のwriteerrordef::ランチャーの連絡先のwriteError),
}
