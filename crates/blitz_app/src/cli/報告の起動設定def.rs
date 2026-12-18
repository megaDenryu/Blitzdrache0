//! @purpose @rejected 終了時や実行中に出す報告の有無を選ぶ起動指定。担当するのは「どの報告を出す実行か」だけであり、報告の中身と出し方は`reports`が持つ。
//!
//! 1つに束ねるのは、どれも対応するCLI引数の指定有無を保つだけの真偽値であり、使い手が`報告要求`と検収の観測の2つに限られるためである。
//! 起動設定の平らな構成へ別々に置くと、報告の種類が増えるたびに起動設定のフィールドが増える。
//! ストリーミングの報告の指定(`--report-streaming`と`--report-streaming-summary`)は、ストリーミング起動設定が持つ。

/// @explain @external @contract @purpose 報告の有無を選ぶ起動指定。フィールドはどれも指定すればtrueで、既定はfalseである。
///
/// - `gpu時間のフレーム別生値`: 分位を独立に計算し直して報告値と突き合わせる検収だけが使う指定であり、行数が測定フレーム数×区間数まで増える。
/// - `実表示時間`: 提示IDと提示待機で実表示間隔を測る。この計測は`vkWaitForPresentKHR`で表示まで描画ループを止める(2026-07-25の実測で毎フレーム約16ms)。フレームペーシングを変えうるため、既存の性能時系列と比較する値を採るときは指定しない。この指定の有無で条件が変わるので、両条件を比べるときは交互に実行して機材側の時間変動を打ち消すこと。
/// - `インスタンス区間`: 可視個体の選別とレンダラーCPU区間を終了時に出す。物量計測専用なのでフレーム時間報告へ相乗りしない。
#[derive(Default)]
pub(crate) struct 報告の起動設定 {
    pub(crate) gpu時間: bool,                    // --report-gpu-times。パス別GPU時間の終了時コンソール出力(判断30)
    pub(crate) gpu時間のフレーム別生値: bool,    // --report-gpu-frame-times。パス別GPU時間の直近の標本へ入る前の生の値をフレーム別に全件出す
    pub(crate) 大気のベイク済み画像パス数: bool, // --report-atmosphere-passes。フレームごとの大気のベイク済み画像生成パス本数を終了時に出す
    pub(crate) フレーム時間: bool,               // --report-frame-times。最初の120フレームを除いたCPU側フレーム間隔分布を終了時に出す
    pub(crate) gpuメモリ: bool,                  // --report-memory。Vulkan専用メモリ確保の現在数・上限・用途別量を終了時に出す
    pub(crate) 描画発行: bool,                   // --report-draw-issue。最終フレームのパス別描画発行数・候補数・可視数・個体数を終了時に出す
    pub(crate) キャスター距離分布: bool,         // --report-caster-distance。最終フレームのキャスター候補をカメラからの階級へ振り分けた分布を終了時に出す
    pub(crate) インスタンス区間: bool,           // --report-instance-sections
    pub(crate) 実表示時間: bool,                 // --report-display-timing
}
