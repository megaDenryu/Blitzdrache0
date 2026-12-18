//! @explain @contract @purpose @see 出力先の宣言: 出力の木の下に、コード健康診断・検収・計測が書き出す出力先をディスク上の入れ子のとおりに書いたパスの木。xtask のコード健康診断の出力の永続化境界である。
//!
//! 出力先の名前を持つのはこのファイルだけである。入口はどれも名前を書かず、`コード健康診断の出力ルート` を1回組み立てて、ここに宣言した出力先の絶対パスを読み出す。
//! ここへ載せるのは入口が実際に読み書きする出力先だけである。使わない項目を宣言すると、読み出しのメソッドが使われないまま残るためである。
//! このファイルはコードの行が100行を超える。出力先1つにつき1つの項目を並べた宣言的なデータであり、入口を足すたびに伸びる。分割すると出力の木の下に何が在るかを1か所で見渡せなくなるため分割しない(宣言的データリテラルとして `_doc/計画/経過観察の記録.md` に載せている)。
//! 参照: `_doc/設計/パスの宣言.md`、`.claude/規約/ツールとドキュメントの配置.md` の「ツールとドキュメントの配置」。

use blitz_dev_build_record::開発中のビルド出力先のパス;

blitz_file::パスの木! {
    /// @explain 計測の入口1つの出力ディレクトリの中身。どの計測の入口出力先もこの構造体で宣言する。
    pub(crate) 計測の出力のパス {
        /// @explain 標本ごとの生値。
        生値: ファイル = "raw.tsv",
        /// @explain 直近の標本ごとの集約。
        直近の標本の集約: ファイル = "window.tsv",
        /// @explain 1回の実行の標準出力。鍵は入口が実行ごとに組む名前である。
        実行のログ(String): ファイルの雛形 = "{}.log",
    }
}

blitz_file::パスの木! {
    /// @explain 出力の木の下の、コード健康診断・検収・計測が書き出す出力先。
    pub(crate) コード健康診断の出力先のパス {
        /// @external @explain debug のビルドの成果物を Cargo が置く場所。いまのビルドが使っている出力の木の直下である。
        デバッグの成果物: ディレクトリ(いま使っている木のデバッグの成果物のパス) = "debug" {
            /// @explain @coupled 開発用の実行ファイルの隣の Web の画面のフォルダー。`editor-browser` がブラウザ側のビルド結果を写す。
            webの画面フォルダー: ディレクトリ(開発用の実行ファイルの隣のwebの画面のフォルダーのパス) = (crate::webの画面のコピー::WEBの画面のフォルダーの名前) {},
        },
        /// @external @explain release のビルドの成果物を Cargo が置く場所。いまのビルドが使っている出力の木の直下である。
        リリースの成果物: ディレクトリ(リリースの成果物のパス) = "release" {
            /// @explain 検収が直に起こすアプリのリリースの実行ファイル。
            アプリの実行ファイル: ファイル = "blitz_app.exe",
            /// @explain @coupled 開発用の実行ファイルの隣の Web の画面のフォルダー。release のビルドが在れば、`editor-browser` がここへも写す。
            webの画面フォルダー: ディレクトリ(開発用の実行ファイルの隣のwebの画面のフォルダーのパス) = (crate::webの画面のコピー::WEBの画面のフォルダーの名前),
        },
        /// @explain 組み立てたエディターのインストーラーと、その材料のライセンス表示。いまのビルドが使っている出力の木の直下である。
        エディターのインストーラー: ディレクトリ(エディターのインストーラーのパス) = "editor_installer" {
            /// @contract 第三者のライセンス表示。インストール先へも同じ名前で入る。
            ライセンス表示: ファイル = "THIRD-PARTY-NOTICES.html",
        },
        /// @explain @coupled 開発中のビルドフォルダー。`playtest-build` が、エディターの実行ファイル・共有DLL・ゲームのDLL・標準ライブラリのDLL・それぞれのデバッグ情報・ビルドの記録・材料のソースルートのファイルを並べる。中のファイルの名前は `blitz_dev_build_record` の同名の型が持ち、ここはフォルダーの名前だけを持つ。
        開発中のビルドフォルダー: ディレクトリ(開発中のビルド出力先のパス) = "playtest",
        /// @explain `auto-exposure` の絵と報告。
        自動露出の検収: ディレクトリ(自動露出の検収のパス) = "auto_exposure" {},
        /// @explain `cloth-night` の絵と報告。
        夜の布の検収: ディレクトリ(夜の布の検収のパス) = "cloth_night" {},
        /// @explain `cloth-night` が監視させるシェーダーの一時コピー。
        夜の布の検収のシェーダー: ディレクトリ(夜の布の検収のシェーダーのパス) = "cloth_night_shaders" {},
        /// @explain `cloth-shadow-order` の絵と報告。
        布の影の順序の検収: ディレクトリ(布の影の順序の検収のパス) = "cloth_shadow_order" {},
        /// @explain `cloth-shadow-order` が監視させるシェーダーの一時コピー。
        布の影の順序の検収のシェーダー: ディレクトリ(布の影の順序の検収のシェーダーのパス) = "cloth_shadow_order_shaders" {},
        /// @explain `cloth-xpbd-reference` の絵と報告。
        布の拘束の基準解の検収: ディレクトリ(布の拘束の基準解の検収のパス) = "cloth_xpbd_reference" {},
        /// @explain `cloth-xpbd-reference` が監視させるシェーダーの一時コピー。
        布の拘束の基準解の検収のシェーダー: ディレクトリ(布の拘束の基準解の検収のシェーダーのパス) = "cloth_xpbd_reference_shaders" {},
        /// @explain `cluster-lights` の絵と報告。
        クラスタ多光源の検収: ディレクトリ(クラスタ多光源の検収のパス) = "cluster_lights" {},
        /// @explain `ibl-step` の絵と報告。
        遠方環境の更新の段差の実測: ディレクトリ(計測の出力のパス) = "ibl_step",
        /// @explain `indirect-probe` の絵と報告。
        遠方環境の派生表現の検収: ディレクトリ(遠方環境の派生表現の検収のパス) = "indirect_probe" {},
        /// @explain `instance-cull` の絵と報告。
        個体の選別の検収: ディレクトリ(個体の選別の検収のパス) = "instance_cull" {},
        /// @explain `instance-cull` が監視させるシェーダーの一時コピー。
        個体の選別の検収のシェーダー: ディレクトリ(個体の選別の検収のシェーダーのパス) = "instance_cull_shaders" {},
        /// @explain `instance-draw` の絵と報告。
        個体の描画の検収: ディレクトリ(個体の描画の検収のパス) = "instance_draw" {},
        /// @explain `instance-draw` が監視させるシェーダーの一時コピー。
        個体の描画の検収のシェーダー: ディレクトリ(個体の描画の検収のシェーダーのパス) = "instance_draw_shaders" {},
        /// @explain `instance-lod` の絵と報告。
        個体の詳細度の検収: ディレクトリ(個体の詳細度の検収のパス) = "instance_lod" {},
        /// @explain `instance-lod` が監視させるシェーダーの一時コピー。
        個体の詳細度の検収のシェーダー: ディレクトリ(個体の詳細度の検収のシェーダーのパス) = "instance_lod_shaders" {},
        /// @explain `instance-stream` の絵と報告。
        個体の読み込みの検収: ディレクトリ(個体の読み込みの検収のパス) = "instance_stream" {},
        /// @explain `instance-stream` が監視させるシェーダーの一時コピー。
        個体の読み込みの検収のシェーダー: ディレクトリ(個体の読み込みの検収のシェーダーのパス) = "instance_stream_shaders" {},
        /// @explain `local-visibility` の絵と報告。
        局所可視性補正の検収: ディレクトリ(局所可視性補正の検収のパス) = "local_visibility" {},
        /// @explain `lod-crack` の絵と報告。
        地形の段差の継ぎ目の検収: ディレクトリ(地形の段差の継ぎ目の検収のパス) = "lod_crack" {},
        /// @explain `gen-atmosphere-reference` が書き出す大気の期待値。
        大気の期待値: ディレクトリ(大気の期待値のパス) = "bruneton_reference" {},
        /// @explain エディター世界の実プレイが読む実行時形式。
        エディター世界の実行時形式: ディレクトリ(エディター世界の実行時形式のパス) = "editor_world_assets" {},
        /// @explain `material-reload-draw` の絵と報告。
        材質の差し替えの描画の検収: ディレクトリ(材質の差し替えの描画の検収のパス) = "material_reload_draw" {},
        /// @explain `bake-building` が焼く実行時形式。
        建物一棟の検証世界の実行時形式: ディレクトリ(建物一棟の検証世界の実行時形式のパス) = "one_building_assets" {},
        /// @explain `origin-invariance` の絵と報告。
        原点移動の不変性の検収: ディレクトリ(原点移動の不変性の検収のパス) = "origin_invariance" {},
        /// @explain `ow4-bench` の報告。
        植生密度別の計測: ディレクトリ(計測の出力のパス) = "ow4_bench",
        /// @explain `ow4-bench` が監視させるシェーダーの一時コピー。
        植生密度別の計測のシェーダー: ディレクトリ(植生密度別の計測のシェーダーのパス) = "ow4_bench_shaders" {},
        /// @explain `point-light-shadow` の絵と報告。
        点光源の影の検収: ディレクトリ(点光源の影の検収のパス) = "point_light_shadow" {},
        /// @explain `shader-reload-draw` の絵と報告。
        シェーダーの差し替えの描画の検収: ディレクトリ(シェーダーの差し替えの描画の検収のパス) = "shader_reload_draw" {},
        /// @explain `shader-reload-draw` が差し替えるシェーダーの一時コピー。
        シェーダーの差し替えの描画の検収のシェーダー: ディレクトリ(シェーダーの差し替えの描画の検収のシェーダーのパス) = "shader_reload_shaders" {},
        /// @explain `sky-draw` の絵と報告。
        空の描画の検収: ディレクトリ(空の描画の検収のパス) = "sky_draw" {},
        /// @explain `sky-lut` の絵と報告。
        大気のベイク済み画像の検収: ディレクトリ(大気のベイク済み画像の検収のパス) = "sky_lut" {},
        /// @explain `sky-time` の絵と報告。
        空の時刻の検収: ディレクトリ(空の時刻の検収のパス) = "sky_time" {},
        /// @explain スモークが焼く実行時形式。
        スモークの実行時形式: ディレクトリ(スモークの実行時形式のパス) = "smoke_runtime_assets" {},
        /// @explain スモークのステージの実行名ごとの入力。
        スモークのステージごとの入力: ディレクトリ(スモークのステージごとの入力のパス) = "smoke_stage_inputs" {},
        /// @explain `surface-layer-draw` の絵と報告。
        地表の層の描画の検収: ディレクトリ(地表の層の描画の検収のパス) = "surface_layer_draw" {},
        /// @explain `temporal-visual` の絵。
        時間再構成の目視: ディレクトリ(時間再構成の目視のパス) = "temporal_visual" {
            /// @explain @contract 時間再構成を効かせた絵の一区画を拡大した絵。鍵は時刻の名前である。
            効かせた絵の拡大(&'static str): ファイルの雛形 = "{}_with_taa_crop.png",
            /// @explain 時間再構成を切った絵の一区画を拡大した絵。
            切った絵の拡大(&'static str): ファイルの雛形 = "{}_without_taa_crop.png",
        },
        /// @explain `terrain-visual` の絵。
        地形の目視: ディレクトリ(地形の目視のパス) = "terrain_visual" {},
        /// @explain `texture-compression` の絵と報告。
        テクスチャ圧縮の検収: ディレクトリ(テクスチャ圧縮の検収のパス) = "texture_compression" {
            /// @explain DamagedHelmet を圧縮せずに撮った絵の一区画を拡大した絵。
            ヘルメットの非圧縮の拡大: ファイル = "helmet_rgba8_crop.png",
            /// @explain DamagedHelmet をブロック圧縮で撮った絵の一区画を拡大した絵。
            ヘルメットのブロック圧縮の拡大: ファイル = "helmet_bc1_crop.png",
        },
        /// @explain `xpbd-solver-bench` の報告。
        拘束の解き方の計測: ディレクトリ(計測の出力のパス) = "xpbd_solver_bench",
        /// @explain `editor-smoke` がファイルを作って保存し開き直すフォルダー。
        エディターの画面の自動テスト: ディレクトリ(エディターの画面の自動テストのパス) = "editor_smoke" {},
        /// @explain `editor-four-views-gpu-time` の計測が、ファイルを新しく作って保存するフォルダー。
        エディターのシーンビュー4つのgpu時間の計測: ディレクトリ(エディターのシーンビュー4つのGPU時間の計測のパス) = "editor_four_views_gpu_time" {},
        /// @explain `editor-web-check` が、画面なしのエディターへプロジェクトフォルダーとして渡すフォルダー。
        エディターのweb確認: ディレクトリ(エディターのWeb確認のパス) = "editor_web_check" {},
        /// @explain `render-digest` の基準の表と入口のログ。
        描画の出力の照合: ディレクトリ(照合先のパス) = "render_digest" {
            基準の表(crate::描画の出力の照合::基準のラベル): ファイルの雛形 = "{}.txt",
            /// @explain @contract 入口1本の1回ぶんの出力のログ。鍵は入口のコマンド名と回の接尾辞を下線で繋いだ名前である。
            入口のログ(String): ファイルの雛形 = "{}.log",
        },
        /// @explain `csm-seam` の絵と由来。
        多段影の継ぎ目の検収: ディレクトリ(多段影の継ぎ目の検収のパス) = "csm_seam" {
            /// @explain 絵の隣に置く、どの構図で撮ったのかの由来。
            由来: ファイル = "由来.txt",
        },
        地形の世界の実行時形式: ディレクトリ(地形の世界の実行時形式のパス) = "terrain_assets" {},
        /// @explain `prop-multi-material-draw` の絵と報告。
        多材質の小物の描画の検収: ディレクトリ(多材質の小物の描画の検収のパス) = "prop_multi_material_draw" {},
        板の世界の実行時形式: ディレクトリ(板の世界の実行時形式のパス) = "runtime_assets" {
            帯の付いた櫃の小物: ファイル = "prop_banded_chest.blitzasset",
        },
        植生の世界の実行時形式: ディレクトリ(植生の世界の実行時形式のパス) = "vegetation_assets" {},
        目視見本の世界の実行時形式: ディレクトリ(目視見本の世界の実行時形式のパス) = "terrain_visual_assets" {
            目視見本: ファイル = "terrain_visual.blitzasset",
        },
        夜の多光源の世界の実行時形式: ディレクトリ(夜の多光源の世界の実行時形式のパス) = "night_lights_assets" {
            夜の多光源: ファイル = "terrain_night_lights.blitzasset",
        },
        屋内の多光源の世界の実行時形式: ディレクトリ(屋内の多光源の世界の実行時形式のパス) = "stone_hut_assets" {
            屋内の多光源: ファイル = "prop_stone_hut_interior.blitzasset",
        },
        テクスチャ圧縮の対照の非圧縮の実行時形式: ディレクトリ(テクスチャ圧縮の世界の実行時形式のパス) = "texture_compression_assets_rgba8" {
            /// @explain @contract 対照の板の実行時形式。安定IDがファイル名になる。
            対照の板: ファイル = "texture_compression.blitzasset",
            /// @explain DamagedHelmet の実行時形式。
            ヘルメット: ファイル = "helmet.blitzasset",
        },
        テクスチャ圧縮の対照のブロック圧縮の実行時形式: ディレクトリ(テクスチャ圧縮の世界の実行時形式のパス) = "texture_compression_assets_bc1",
        /// @purpose ブロック圧縮の焼きが再現することを確かめるために焼き直した実行時形式。
        テクスチャ圧縮の対照のブロック圧縮の再現の実行時形式: ディレクトリ(テクスチャ圧縮の世界の実行時形式のパス) = "texture_compression_assets_bc1_repeat",
        テクスチャ圧縮のヘルメットの非圧縮の実行時形式: ディレクトリ(テクスチャ圧縮の世界の実行時形式のパス) = "texture_compression_helmet_rgba8",
        テクスチャ圧縮のヘルメットのブロック圧縮の実行時形式: ディレクトリ(テクスチャ圧縮の世界の実行時形式のパス) = "texture_compression_helmet_bc1",
        /// @contract @coupled 場所巡りの世界の実行時形式。名前は `blitz_game_host` の `ビルドの出力のパス` の `場所巡りの世界の実行時アセットフォルダー` と同じでなければならない(xtask はそのクレートに依存できない)。
        場所巡りの世界の実行時形式: ディレクトリ(場所巡りの世界の実行時形式のパス) = "fox_tour_assets" {},
        /// @explain スモークが焼く前にソースアセットを写す一時コピー。
        スモークのソースアセットの一時コピー: ディレクトリ(スモークのソースアセットの一時コピーのパス) = "smoke_assets" {},
        /// @explain コード健康診断の標準列のログ。いまのビルドが使っている出力の木の下に置く。
        コード健康診断のログ: ディレクトリ(コード健康診断のログ保存先のパス) = "verify-logs" {
            /// @explain @purpose `cargo xtask conform` が1回の実行につき1行(JSON)書き足す、工程ごとの所要時間の履歴。前の回と比べて遅くなったかを後から読むために残す。
            conformの時間の履歴: ファイル = "conform の時間.jsonl",
            /// @explain @purpose `cargo xtask verify` が1回の実行につき1行(JSON)書き足す、段ごとと全体の所要時間の履歴。どこが遅いかを後から読むために残す。
            コード健康診断の時間の履歴: ファイル = "verify の時間.jsonl",
        },
    }
}
