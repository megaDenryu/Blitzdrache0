//! @explain @purpose 依存ごとに許される機能の台帳。担当するのは、どの依存がどの機能を有効にしてよいかの正本を持つことだけである。
//!
//! 検査の工程から分けているのは、依存や機能を足すときに触るのがこの台帳だけであり、工程の側は触らないためである。
//! 触れる対象と変わる理由が別であることが分ける根拠である。

/// @explain @purpose 台帳の1行。const の表として持つ記録であり、振る舞いを持たないためフィールドをそのまま読ませる。
pub(super) struct 機能台帳の項 {
    pub(super) 依存名: &'static str,
    pub(super) 既定機能を使うか: bool,
    pub(super) 機能一覧: &'static [&'static str],
}

impl 機能台帳の項 {
    pub(super) const fn new(依存名: &'static str, 既定機能を使うか: bool, 機能一覧: &'static [&'static str]) -> Self {
        Self {
            依存名, 既定機能を使うか, 機能一覧
        }
    }
}

/// @explain 既定機能を切るのはimageとegui-winitとwinresourceとqrcodeとtimeの5件、機能を明示するのはimageとgltfとserde_jsonとserdeとtokioとtower-httpとlogとegui-winitとtimeの9件である。
pub(super) const 機能台帳: [機能台帳の項; 39] = [
    機能台帳の項::new("arrayvec", true, &[]),
    機能台帳の項::new("trash", false, &["coinit_apartmentthreaded"]),
    機能台帳の項::new("ash", true, &[]),
    機能台帳の項::new("ash-window", true, &[]),
    機能台帳の項::new("winit", true, &[]),
    機能台帳の項::new("raw-window-handle", true, &[]),
    機能台帳の項::new("glam", true, &[]),
    機能台帳の項::new("thiserror", true, &[]),
    機能台帳の項::new("log", true, &["std"]),
    機能台帳の項::new("gltf", true, &["extras"]),
    機能台帳の項::new("base64", true, &[]),      // glTF の取り込みで新設。blitz_gltf_importのみが依存し、.gltf の中の data: の URI を読む
    機能台帳の項::new("urlencoding", true, &[]), // 同上。URI の % の符号化を戻す
    機能台帳の項::new("image", false, &["png", "jpeg"]),
    機能台帳の項::new("serde_json", true, &["raw_value"]),
    機能台帳の項::new("rayon", true, &[]),
    機能台帳の項::new("egui", true, &[]),
    機能台帳の項::new("egui-winit", false, &["clipboard"]), // OS のクリップボードへコピーした文を渡すために clipboard だけを有効にする(README「利用ライブラリ」egui + egui-winit)
    機能台帳の項::new("crossterm", true, &[]),
    機能台帳の項::new("ctrlc", true, &[]),
    機能台帳の項::new("win32job", true, &[]),
    // @purpose ゲーム開発用エディター段1で新設。editor_serverのみが依存する
    機能台帳の項::new("serde", true, &["derive"]),
    機能台帳の項::new("axum", true, &[]),
    機能台帳の項::new("tokio", true, &["rt-multi-thread", "macros", "net", "fs", "sync"]),
    機能台帳の項::new("tower", true, &[]),
    機能台帳の項::new("tower-http", true, &["fs"]),
    機能台帳の項::new("ts-rs", true, &[]),
    機能台帳の項::new("ron", true, &[]),                 // 物語編集の道具のコアで新設。blitz_story_editing_coreのみが依存し、移植元の保存の形(RON)を読み書きする
    機能台帳の項::new("crc32fast", true, &[]),           // テクスチャと材質(#344)の容れ物の形式で新設。blitz_editor_coreのみが直接依存し、保存単位の照合値(CRC-32)を計算する
    機能台帳の項::new("graphite", true, &[]),            // Issue #187 で新設。blitz_escaのみが依存するgit依存であり、版を綴らない
    機能台帳の項::new("sengen_egui", true, &[]),         // ネイティブ版エディターの手順(9)で新設。エディターのクレートだけが依存するgit依存であり、rev でコミットを固定する
    機能台帳の項::new("rfd", true, &[]),                 // ネイティブ版エディターの PR #223 のタスク3で新設。blitz_editor_viewのみが依存する(判断19)
    機能台帳の項::new("qrcode", false, &[]),             // Web の画面のパネルの QR コードで新設。blitz_editor_viewのみが依存し、既定機能のimageとsvgを切る
    機能台帳の項::new("winresource", false, &[]),        // エディターのアプリのアイコンの埋め込みで新設。blitz_editorのビルドスクリプトのみが使い、既定機能のtomlを切る
    機能台帳の項::new("libloading", true, &[]),          // 試遊のDLLで新設。blitz_game_dll_loaderのみが直接依存し、ゲームのDLLを実行時に読み込む(ashの既定機能loadedも推移する依存として使う)
    機能台帳の項::new("proc-macro2", true, &[]),         // ゲームの物の型とコンポーネントの derive(#373 の任務B)で新設。blitz_game_deriveのみが直接依存する
    機能台帳の項::new("quote", true, &[]),               // 同上
    機能台帳の項::new("syn", true, &[]),                 // 同上。既定機能の derive と parsing で struct と enum と属性を読む
    機能台帳の項::new("cpal", true, &[]),                // 声の再生の最小の通し(#517)で新設。blitz_audio_outputのみが Windows のビルドでだけ依存し、OS の音の出口を開く
    機能台帳の項::new("time", false, &["local-offset"]), // ログとランチャーの時刻を地域の時刻で見せる(#562)ために新設。blitz_logのみが依存し、OSの地域の時差を読む機能だけを有効にする
];
