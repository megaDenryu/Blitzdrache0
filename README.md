# Blitzdrache0

Blitz（稲妻）+ Drache（竜）。Rust + Vulkan による自作ゲームエンジン。

デバイスの理論値性能を志向し、汎用エンジン（Unity/Unreal）が払う汎用性の税金を避けるため、Vulkan を生バインディング（ash）で直接扱う。
安全性は「あらゆる使い方を安全にする汎用ラッパー」ではなく「このエンジンの使い方だけを露出する狭い型安全層」で担保する。

## アーキテクチャ

```
ゲームロジック: blitz_game（安全なRust）
   ↓
blitz_engine: シーン・アセット・マテリアル（安全なRust）
   ↓
blitz_render: レンダーグラフ + リソースシステム ← 自作の型安全層 = エンジン中核
   ↓
ash（unsafe は blitz_render の実装内部に封じ込め）

glTF・画像 → blitz_asset_compiler → アセット実行時形式 → blitz_engine
高さ格子・地表材質の重み格子 → blitz_asset_compiler（blitz_terrain_bake で地面を焼く） → アセット実行時形式
部品のglTF → blitz_asset_compiler（接合点の読み） → blitz_assembly（カタログと組み立て） → 配置列
```

層 = クレートとして分割し、依存方向を Cargo でコンパイル時に強制する。
`blitz_render` 以外の全クレート（`blitz_app` / `blitz_app_dev` / `blitz_appearance` / `blitz_art_nouveau_ornament` / `blitz_art_nouveau_ornament_egui` / `blitz_assembly` / `blitz_asset_compiler` / `blitz_audio` / `blitz_audio_output` / `blitz_chunk_editing_core` / `blitz_chunk_editing_view` / `blitz_collision` / `blitz_design` / `blitz_dev_build_record` / `blitz_display` / `blitz_ecs` / `blitz_editor` / `blitz_editor_core` / `blitz_editor_dev` / `blitz_editor_ui_catalog` / `blitz_editor_view` / `blitz_engine` / `blitz_engine_shared` / `blitz_esca` / `blitz_file` / `blitz_game` / `blitz_game_host` / `blitz_game_rules` / `blitz_math` / `blitz_running_world` / `blitz_scene_conversion` / `blitz_shader_spirv` / `blitz_sim` / `blitz_terrain_bake` / `blitz_world_execution`）は `#![forbid(unsafe_code)]` を宣言しており、unsafe が blitz_render の外に書かれることも機械的に禁止される。例外は試遊のための2か所だけである。読み込み器 `blitz_game_dll_loader` は、クレートの根が `#![deny(unsafe_code)]` で、`dllの操作.rs` の1つのモジュールだけが unsafe を許す。ゲームのDLLのクレート `blitz_game_rules_dll` も、根が `#![deny(unsafe_code)]` で、入口の関数1つだけが unsafe を許す。

| クレート | 役割 | 制約 |
|---|---|---|
| `crates/blitz_app` | 本体のライブラリと本番のゲームの実行ファイル。コンポジションルート(ホスト)。ウインドウ生成・レンダラーと資源の配線・視点とカメラの追従・1描画の工程の並び・入力の取り込み・画面へ重ねるUI・起動引数からの変換と、世界実行のクレートとゲームの規則の実装のクレートの配線。開発用の画面を差し込む入口(入口の関数・トレイト `開発用の画面` とその材料の型・表示設定とその操作・`開発の道具`)だけを公開し、開発用の画面の中身は知らない | unsafe禁止。ゲームの世界を進めるロジックは世界実行のクレートへ置き、ここには書かない |
| `crates/blitz_app_dev` | 開発用のゲームの実行ファイル(実行ファイルだけ)。本体 `blitz_app` の入口へ開発用の画面(パス別GPU時間・フレーム時間・検証層の指摘件数・露出とブレンドのスライダー・移動とカメラの計器)を差し込んで起動する。開発用の画面は起動の時点から出し、F3 で隠す。本体はこのクレートを知らず、配るゲームのビルドには入らない | unsafe禁止。本体の入口を通してだけ表示設定を変える |
| `crates/blitz_appearance` | 見え方の描画入力の組み立て(裁定待ちの語)。空・大気・遠方環境・照明と露出の方式・視点の毎フレームの描画入力と、その継続状態(時刻・焼き直しの判断・視点の履歴)を作る。ゲームとエディターが共有する | unsafe禁止。blitz_engine・blitz_math・blitz_render・thiserror 以外に依存しない |
| `crates/blitz_art_nouveau_ornament` | ミュシャ風の装飾の核(クレート名は裁定待ちの語)。エディターだけが使う。最終モックの植物の核・器官の絵・飾りの形(二重線の輪郭)を、Canvas の描き方を写した描く操作の列(経路・塗る・線を引く・変換の積み重ね・不透明度・凸の切り抜き)へ書く。幾何・リトグラフの色とグラデーション・補間と決まった種の乱数も持つ | unsafe禁止。blitz_design・thiserror 以外に依存しない(egui を知らない)。ゲームの実行ファイルの側のクレートはこのクレートに依存しない |
| `crates/blitz_art_nouveau_ornament_egui` | ミュシャ風の装飾を egui の図形へ変えるクレート(クレート名は裁定待ちの語)。エディターだけが使う。描く操作の列から、曲線の分割・塗りの三角形分け・グラデーション・縁のなめらかさ・切り抜きを済ませた egui の図形を作り、植物の絵の控えと飾りの図形の控えを持つ。Canvas の再現の判断をこの1か所に閉じる | unsafe禁止。blitz_art_nouveau_ornament・blitz_design・egui 以外に依存しない。ゲームの実行ファイルの側のクレートはこのクレートに依存しない |
| `crates/blitz_assembly` | 部品の接合点・カタログ・接合の計算・展開。glTFもファイルシステムも知らない純粋計算 | unsafe禁止。gltfとimageに依存しない |
| `crates/blitz_asset_compiler` | glTFと画像を検証してアセット実行時形式へ変換する開発時層 | unsafe禁止。gltf/image型を公開APIへ露出しない |
| `crates/blitz_audio` | 音の世界の純粋な核。音の波形(標本化周波数・チャンネルの数・16ビットの整数の標本の列)と、WAV のバイト列から音の波形を読むことと、声のミキサー(鳴らしている波形を音の出口の形へ周波数を合わせて書き込む計算)を持つ。OS も機器も知らない。設計は `_doc/設計/音の世界と声の再生.md` | unsafe禁止。blitz_design・thiserror 以外に依存しない |
| `crates/blitz_audio_output` | 音の世界の出口。OS の音の出口を開き、ミキサーを別のスレッドで回し、主スレッドから声を鳴らす・止めるを受け取る `音の世界` を持つ。音を出すスレッドで確保・解放・ロックの待ち・ファイルの読み込みをしない。設計は `_doc/設計/音の世界と声の再生.md` | unsafe禁止。blitz_audio・blitz_design・thiserror と、Windows のビルドでだけ cpal に依存する。Windows 以外では音の出口を開けないとして声を鳴らさない |
| `crates/blitz_file` | ファイルの読み書きの基盤。パスの宣言の基底の型(ディレクトリ名・ファイル名・拡張子・相対と絶対のパス)と宣言のマクロ `パスの木!`、アトミック書き込み(同じディレクトリの一時ファイルへ書いてから改名する書き込み)と一時ファイルの接尾辞の正本。資産のコンパイラ・editor_server・エディター基盤のコア・blitz_engine・blitz_app が使う(参照: `_doc/設計/パスの宣言.md`) | unsafe禁止。依存ゼロ |
| `crates/blitz_chunk_editing_core` | チャンク編集の道具のコア(ネイティブ版エディターの層5のうち画面を持たない側)の最小の縦切り。チャンク1つの高さ場の編集ファイル・盛る・削る・平す・水平にするの4つの押し当てと、押し当ての列を持つ造成Command・ドラッグ中の仮の地形・保存の形。チャンク座標を自分の型で持つ | unsafe禁止。blitz_design・blitz_editor_core・blitz_math・thiserror 以外に依存しない。blitz_engine と画面と描画を推移的にも知らない |
| `crates/blitz_chunk_editing_export` | 編集中の世界のファイルを書き出すクレート(開発中のビルドだけが使う。エディターの feature `試遊` の下の依存)。チャンク編集の道具のコアの世界のファイルを、コンパイラのエディターの世界の材料の形へ変換し、再生のための書き出し先へ焼く。保存していない編集を含む世界を再生で遊ぶために使う。設計は `_doc/設計/試遊の編集した世界の再生の実装の設計.md` の3.2 |
| `crates/blitz_chunk_editing_view` | チャンク編集の道具の画面(ネイティブ版エディターの層5のうち画面を持つ側。クレート名は裁定待ちの語)。道具のコアのファイルを、地形のベイクと描画の形式への変換を通してレンダラーの描画束と描画項目の台帳へ載せるか差し替える(ファイルを絵へ変える処理。判断18)。あわせてブラシの入力(カーソルが指す地面の点の求め方・ブラシの設定のパネル・ブラシのドラッグ・ブラシの範囲の輪)を持つ | unsafe禁止。blitz_chunk_editing_core・blitz_design・blitz_display・blitz_editor_core・blitz_editor_draw_bundle・blitz_editor_view・blitz_engine・blitz_math・blitz_render・blitz_scene_conversion・blitz_terrain_bake・sengen_egui・thiserror 以外に依存しない |
| `crates/blitz_collision` | 形状の表現・幾何問い合わせ・詳細衝突計算・形状内の空間探索の数学 | unsafe禁止。blitz_mathとthiserror以外に依存しない |
| `crates/blitz_component_behavior` | コンポーネントとゲームの物の型の基本的な振る舞いを表す2つの trait(型が実装する約束)と、不変の識別子、ゲームの物の型の欄で使うハンドルの型を持つ | unsafe禁止。blitz_design 以外に依存しない。配布するゲームに入る |
| `crates/blitz_design` | 共通設計語彙。Rust上の型が設計上何として解釈されるか(データの役割: 状態・コマンド・イベント・規則・解釈前の入力(生入力と中間入力)・観測。存在の分類: 値オブジェクト・エンティティ・エンティティ識別子。変更可能性: 不変エンティティ・可変エンティティ。関数境界の役割: 必須入力の組と任意の設定の束と評価の排他的な帰結)を宣言する設計解釈マーカーと射影・解釈の関数型 | unsafe禁止。依存ゼロ |
| `crates/blitz_dev_build_record` | 開発中のビルドの記録のクレート。記録の形・記録のファイル名・ファイルの内容の識別値の計算・実際のファイルと記録の照らし合わせ・材料のソースルートのファイル(リポジトリの `assets` の絶対パスを1行で書いたファイル)の宣言と読み書きを1か所に持つ。`cargo xtask playtest-build` が記録と材料のソースルートのファイルを書き、読み込み器が記録を、エディターの再生の層の実装が材料のソースルートのファイルを読む(参照: `_doc/設計/エンジンのAPI/blitz_dev_build_recordのAPI.md`) | unsafe禁止。blitz_file 以外に依存しない。本番のビルドに入らない |
| `crates/blitz_display` | アプリのウインドウ(裁定待ちの語)。1つのウインドウに結び付いたレンダラーと、eguiの入力と描画データへの変換を所有する型と、SPIR-Vのバイト列から描画用のシェーダーを組む埋め込みシェーダーの組み立てを持つ。ゲームとエディターが共有する | unsafe禁止。blitz_design・blitz_render・blitz_shader_spirv・winit・egui・egui-winit・thiserror 以外に依存しない。白リストは blitz_app の行に含まれる依存だけを書く |
| `crates/blitz_ecs` | ゲーム世界の個体群の基盤。実行時個体IDと生存台帳、個体構成要素格納先と問い合わせ | unsafe禁止。thiserror以外に依存しない |
| `crates/blitz_editor` | エディターの実行ファイル(ネイティブ版エディターの層6。コンポジションルート。クレート名は仮の名前であり裁定待ちの語)。インストーラーで配り、リポジトリの外で動く。今は、ウインドウ1つに層4の画面(blitz_editor_view)を組み、パネルを置き直せ、シーンビューを何枚でも開け、終了するときにパネルの並べ方を利用者ごとの設定として保存して次の起動で戻す。起動直後はファイルを開いていない状態(地面を描かない)で始まる。Ctrl+N で保存先を選んで新しい世界のファイル(1辺1024メートル・4×4のチャンク・高さ0で草だけ。植生散布は初期の設定で効くため木が並ぶ)を作り、Ctrl+O・Ctrl+S・Ctrl+W で開く・保存する・閉じる(拡張子 `.blitzchunk`)。開いているファイルは層5の道具の画面(blitz_chunk_editing_view)が焼いて、開いているシーンビューの欄の矩形へゲームと同じ見え方で1フレームにまとめて描く。待機型のイベントループは、描画を続ける理由が無いあいだ眠る。 | unsafe禁止。実行時にリポジトリの中のファイルとビルドの出力先を読まない(`cargo xtask conform` が検査する)。共有の層ではなく、sengen_egui に依存してよいのはこのクレートと blitz_editor_view と blitz_chunk_editing_view だけである。Windows 向けのビルドでは、ビルドスクリプトが `installer/icon/blitz_editor.ico` をアプリのアイコンとして実行ファイルへ埋め込み、ウインドウはそれを実行時に自分のリソースから読む |
| `crates/blitz_editor_dev` | 本体 `blitz_editor` に依存する開発用のエディターの実行ファイル(実行ファイルだけ)。エディター自体を確かめる機能(シーンビュー4つの GPU 時間の計測と画面の自動テスト)と、再生の操作・再生中のゲームビューへのキーとマウスのボタン・ゲームビューの絵の PNG の書き出し・人物定義のファイルの書き換えを台本で行う起動(`--play-script`。feature `試遊` を付けて `cargo xtask playtest-build` が組む)を持つ。起動の引数 `--screen-check` で、決まった回数だけ描き、新しく作る・ブラシで盛る・取り消す・やり直す・保存する・閉じる・開き直すの通しの自動テストを通して、画面が出たことと開き直した高さ場が保存前と一致することを判定する(`cargo xtask editor-smoke`)。インストーラーには入らない | unsafe禁止。`blitz_editor` の公開の口だけを使う |
| `crates/blitz_editor_core` | エディター基盤のコア(ネイティブ版エディターの層3)。編集ファイルの開閉と保存・操作コマンドの適用と取り消しとやり直し・操作の履歴と保存済みかどうか・検査の結果の型。道具の資源の形は道具のコアが決める | unsafe禁止。blitz_file・blitz_design・blitz_math・crc32fast・log・thiserror 以外に依存しない。`log` は末尾へ足せなかった理由を警告としてログへ書くためであり、層3は `log` のログを出すマクロだけを使い、ログをファイルへ書く crate(blitz_log)は知らない。画面と描画を推移的にも知らない |
| `crates/blitz_form_version_json` | 保存の形のバージョンの組を JSON で読み書きする規則(鍵の名前・前の書き方の読み替え・組を先に読んで判定してから本体を読む手順・組と本体を並べて書く手順)。層3の上で、層5の核と層6が使う。クレート名は裁定待ちの語 | unsafe禁止。blitz_design・blitz_editor_core・serde・serde_json 以外に依存しない |
| `crates/blitz_editor_ui_catalog` | UI のカタログの実行ファイル(実行ファイルだけ。クレート名は仮の名前であり裁定待ちの語)。エディターとは別の開発の道具であり、SengenEgui の部品の種類(`入力の部品`・`表示の部品`・`容器` の選択肢1つにつき1行)と状態(ふだん・乗っている・押している・選ばれている・入力中・使えない)を、エディターのデザイン(標準とミュシャ風)で描いて1つの表に並べる。画面は、ブリッツランチャーと同じ UI だけを描くアプリのウインドウで開き、部品はすべて SengenEgui で組む。描き手は blitz_editor_view の `ミュシャ風の装飾` から、エディターと同じ組で得る。ミュシャ風のときは、マスごとに描き手が呼ばれた部品の種類を、描いたときに記録して注記に出す。`cargo xtask ui-catalog` で起動する。インストーラーに入れない | unsafe禁止。`[lib]` を持たないため、ほかのクレートは依存できない。blitz_art_nouveau_ornament(マスの注記の計測)・blitz_design・blitz_display・blitz_editor_view・blitz_file(書き出しの出力先のパスの宣言)・blitz_render(描画の失敗の型を名指すためだけ。書き出しの読み戻しにも使う)・egui(画面の描画の署名が受ける型だけ。書き出しの読み戻しにも使う)・sengen_egui・thiserror・winit 以外に依存しない。エディター本体(blitz_editor)・エンジン・ゲームを知らない |
| `crates/blitz_editor_view` | エディター基盤の画面(ネイティブ版エディターの層4。クレート名は裁定待ちの語)。SengenEgui で組む上の2つの領域(ツールバー・お知らせ欄)と、その下でパネル(シーンビュー・見下ろし図・インスペクター・棚・配置情報の一覧・Webの画面)を置き直せる並べ方の容器と、パネルの並べ方の規則(初めの並べ方・並べ方の見本・パネルを開く規則)と、シーンビューごとの欄が知らせた前回の状態から答える入力の振り分けとシーンビューの配置。ファイルの開閉(新しく作る・開く・保存する・閉じると未保存のファイルの確認)と Ctrl+N/O/S/W の受け取りと、未保存の印 `*` を付けたウインドウの題名 | unsafe禁止。blitz_design・blitz_display・blitz_editor_core・egui・qrcode・rfd・sengen_egui・serde・thiserror 以外に依存しない。rfd と qrcode に依存してよいのはこのクレートだけである。エンジン・見え方・地形・winit・ゲームドメインを知らない |
| `crates/blitz_engine` | シーン・アセット・マテリアル。描画内容をレンダーグラフへ翻訳 | unsafe禁止。ash に依存しない |
| `crates/blitz_engine_shared` | エンジンの共有DLL(dylib)を組むクレート。ソースは依存の再公開だけを持つ。ゲームのクレートの依存の閉包(直接の依存と、そこから推移してたどれる依存の全部)と、エディターとゲームが共に使うものを含む。開発中のビルドだけに入り、エディターは feature `試遊` のときだけ依存する(参照: `_doc/設計/エンジンのAPI/blitz_engine_sharedのAPI.md`) | unsafe禁止。ゲームのクレートと読み込み器と xtask は依存しない。本番のビルドに入らない(開発中のビルドを組むコマンドだけが組む) |
| `crates/blitz_esca` | ゲーム『Esca』のロジック層。旅行者の居場所・意図・出来事・歩行の規則と、地点と経路(区域・通り口・経路の開閉)と、旅の1刻みの組み立て | unsafe禁止。blitz_design と blitz_math と thiserror と graphite 以外に依存しない |
| `crates/blitz_game` | ゲームの部品。確定済みの操作入力・世界の形を尋ねる口・胴体の移動・掃引・接地・遮蔽と復帰・表示距離の決定・プレイヤーの状態など、どのゲームも使える部品。具体のゲームの状態はこのクレートへ置かない | unsafe禁止。blitz_math と blitz_design 以外に依存しない |
| `crates/blitz_game_catalog` | ゲームの物とコンポーネントの目録の型と、欄の記述・欄の値・不変の識別子・参照の値の型を持つ。目録のファイルのパスを宣言し、形式のバージョンを確かめて目録を読み書きする | unsafe禁止。blitz_design・blitz_file・serde・serde_json 以外に依存しない |
| `crates/blitz_game_catalog_export` | ゲームのクレートが公開する型の一覧から目録を組み、引数のプロジェクトフォルダーの作業フォルダー `.blitz/` の下の `ゲームの目録.json` に書き出す実行ファイル(`.blitz/` が無ければ作る) | unsafe禁止。blitz_file・blitz_game_catalog・blitz_game_rules・blitz_editor_core(作業フォルダーのパスを直下の項目の表から組むため)以外に依存しない。実行ファイルを組むには feature `editor` が要る |
| `crates/blitz_game_derive` | ゲームの物の型・ゲームのコンポーネント・欄の選択肢の derive を持つ手続きマクロのクレート。目録に載せる宣言の実装は、展開先で feature `editor` が有効なときに組む | unsafe禁止。syn・quote・proc-macro2 以外に依存しない |
| `crates/blitz_game_dll_loader` | 読み込み器。エディターがゲームのDLLを、ビルドの記録と照らし合わせてから読み込み、入口と世界実行の寿命を保ち、外す。DLL の中を指す値は全部、このクレートの型の中に DLL の持ち主と一緒に置く(参照: `_doc/設計/エンジンのAPI/blitz_game_dll_loaderのAPI.md`) | unsafe は `dllの操作.rs` の1つのモジュールだけに許す。blitz_world_execution・blitz_dev_build_record・blitz_file・libloading・thiserror 以外に依存しない。共有DLLのクレートに依存しない。本番のビルドに入らない |
| `crates/blitz_game_host` | ホストの部品のクレート。ホスト(ウインドウとイベントループを持ち、動いている世界を進めて描く側。単独で起動したときは `blitz_app`、再生のときはエディター)が使う部品を持つ。winit の出来事をゲームとカメラへの入力へ確定する入力層、ゲームが宣言した画面の板を egui で描く関数、シーンの既定とホストの上書きから再生の構成値を組む口である(参照: `_doc/設計/試遊のホストの部品の実装の設計.md`) | unsafe禁止。共有DLLに入れず、配布するゲームのビルドの `blitz_app` と、feature `試遊` のエディターの実行ファイルへ静的に入る。動いている世界は winit・egui・起動引数の型を知らないため、これらを知る部品をこのクレートが持つ。依存は blitz_running_world・blitz_world_execution・blitz_game・blitz_engine・blitz_render・blitz_appearance・blitz_math・blitz_audio・blitz_audio_output・winit・egui・thiserror に限る |
| `crates/blitz_game_rules` | ゲームの規則の実装。具体のゲーム「キツネの場所巡り」「歩くだけ」の `ゲームの規則` の実装と、2つのゲームに固有の状態(キツネの場所巡りの進行・歩くだけの状態)と、2つが共有するプレイヤーのエンティティID・読込時の向き・決定的な操作の台本・ゲーム操作の出どころ・再生の選択肢。世界実行のクレートの上に載り、動いている世界のクレートを知らない(参照: `_doc/設計/世界実行のクレートの切り出しの実装の設計.md`) | unsafe禁止。blitz_design・blitz_world_execution・blitz_game・blitz_engine・blitz_math・blitz_render・blitz_person・blitz_progress・blitz_rpg_conversation 以外に依存しない。winit・egui・blitz_display・blitz_app を知らない |
| `crates/blitz_game_rules_dll` | ゲームのDLL(dylib)を組むクレート。ゲームのクレート `blitz_game_rules` を、入口の関数 `blitz_game_dll_entry` 1つで外へ公開する。開発中のビルドだけに入る | 入口の関数1つだけが unsafe を許す(`#[unsafe(no_mangle)]`)。blitz_game_rules と共有DLLのクレート以外に依存しない。本番のビルドに入らない |
| `crates/blitz_math` | 座標系フレームと単位を区別する数学型 | unsafe禁止。glam型を公開APIへ露出しない |
| `crates/blitz_person` | 実行時の人物の名簿(クレート名は裁定待ちの語)。ベイクした世界に置いた人物(識別子・名前・チャンク座標・チャンクの中の位置)の名簿と、人物ごとの会話の場面を進行の定義と一緒に持つ台本と、その2つの組の、実行時のバイト列の読み書きと、カタログからの読み込みを持つ。配布するゲームに入る。設計は `_doc/設計/人物定義.md` | unsafe禁止。blitz_design・blitz_engine・blitz_file・blitz_math・blitz_progress・blitz_rpg_conversation・thiserror 以外に依存しない。エディターの核と serde を知らない |
| `crates/blitz_person_editing_core` | 人物定義の核(ネイティブ版エディターの層5のうち画面を持たない側。クレート名は裁定待ちの語)。人物定義(拡張子 `blitzperson`)と暫定の配置ファイルの形と保存の形と組・プロジェクトフォルダーの `人物/` のフォルダーの読み込みと検査(場面が指す章と時間帯の名前が進行の定義にあるか)・台詞の識別子の導き方を持つ。エンジンもゲームも実行時の形も知らない。設計は `_doc/設計/人物定義.md` | unsafe禁止。blitz_audio・blitz_chunk_editing_core・blitz_design・blitz_editor_core・blitz_file・blitz_form_version_json・blitz_math・blitz_progress・blitz_progress_editing_core・blitz_rpg_conversation・serde・serde_json・thiserror 以外に依存しない |
| `crates/blitz_progress` | 進行の語彙(クレート名は裁定待ちの語)。章と時間帯の名前・進行の定義(名前の一覧)・名前から番号を特定する関数・進行の時点・進行の条件が時点に合うかの判定を持つ。エディターとゲームが共有する。設計は `_doc/設計/進行の定義.md` | unsafe禁止。blitz_design・thiserror 以外に依存しない。serde もエディターの核もエンジンも知らない |
| `crates/blitz_progress_editing_core` | 進行の定義のファイル(`進行/進行の定義.json`)の保存の形と組・プロジェクトフォルダーからの読み込みを持つ(層5の核。クレート名は裁定待ちの語)。設計は `_doc/設計/進行の定義.md` | unsafe禁止。blitz_design・blitz_editor_core・blitz_file・blitz_form_version_json・blitz_progress・serde・serde_json・thiserror 以外に依存しない |
| `crates/blitz_rpg_conversation` | RPG の会話の語彙(クレート名は裁定待ちの語)。場面の判定(最後に当たった場面・話しかけられるか)と台詞の識別子の値の型を持つ。エディターとゲームが共有する。設計は `_doc/設計/進行の定義.md` | unsafe禁止。blitz_design・blitz_progress 以外に依存しない。エンジンを知らない |
| `crates/blitz_editor_draw_bundle` | 道具の画面(層5)が共有する、レンダラーへ描画束を登録するエディターだけの部品。クレート名は裁定待ちの語。描画束の出どころの持ち主と台帳を対で持つ型・借りた登録先・エディターが使う描画束の番号の範囲を持つ | unsafe禁止。blitz_engine・blitz_render・blitz_scene_conversion・thiserror 以外に依存しない |
| `crates/blitz_model_editing_view` | モデル編集の道具の画面(ネイティブ版エディターの層5のうち画面を持つ側。クレート名は裁定待ちの語)。層4の「ファイルを映すパネル」を実装し、モデル編集のパネル(層の行・選んだ層の欄・鏡に写す層の足し引き)・UV のパネル・画像と材質のパネル・木の一覧のパネル・ゲームオブジェクトのインスペクターの木を SengenEgui で組み、選んでいるゲームオブジェクトの形と薄く描く形の表示を持つ。確定した欄の変更は、プレハブのコマンドにして返し、層の積み重ねを直に書き換えない。木の一覧のパネルの「glTF から取り込む…」は、取り込みのクレートでコマンドを組む | blitz_design・blitz_display・blitz_editor_core・blitz_editor_draw_bundle・blitz_editor_view・blitz_engine・blitz_gltf_import・blitz_math・blitz_model_editing_core・blitz_model_runtime_mesh・blitz_prefab_editing_core・blitz_render・blitz_scene_conversion・sengen_egui・thiserror 以外に依存しない |
| `crates/blitz_model_runtime_mesh` | 形をエンジンのメッシュにする変換(ネイティブ版エディターの層5のうち画面を持たない側。クレート名は裁定待ちの語)。形の計算した結果から、面を扇に分け、面ごとに平らな法線と接線と v を反転した UV を持つ、材質スロットごとのプリミティブのメッシュと、テクスチャを持たない描画の材質を作る。エディターの表示とプレハブのコンパイルが同じ変換を通る。egui も描画も知らない。設計は `_doc/設計/プレハブの実行用のデータ構造へのコンパイルの実装の設計.md` | blitz_design・blitz_engine・blitz_math・blitz_model_editing_core 以外に依存しない |
| `crates/blitz_prefab_editing_core` | プレハブ(ゲームオブジェクトの木・形Map・ファイル全体の値(モデルの骨格・画像・材質)・アセットの識別子)の編集のコア(ネイティブ版エディターの層5のうち画面を持たない側。クレート名は裁定待ちの語)。ゲームオブジェクトの木の不変条件・木のコマンド・形のコマンドとファイル全体の値のコマンドを包んだプレハブのコマンド・ワールド変換と親の付け替えの近似・保存の形(拡張子 `blitzprefab`・固定識別値 `BLITZPFB`)・層3のファイルの種類の実装を持つ。画面も描画も egui もゲームも知らない。設計は `_doc/設計/パーツとゲームの物の木.md` | blitz_design・blitz_editor_core・blitz_math・blitz_model_editing_core・serde・serde_json・thiserror 以外に依存しない |
| `crates/blitz_prefab_editing_export` | プレハブを実行用のデータ構造へコンパイルする書き出し(ネイティブ版エディターの層5のうち画面を持たない側。`blitz_chunk_editing_export` と同じ位置。クレート名は裁定待ちの語)。プレハブから動く部分木の根を割り出し、根でないゲームオブジェクトの変換を掛け切り、形の描き方をまとめる・インスタンス・スキンに分けた置き方の計画を作り、それからエンジンの実行用のプレハブの値を組む。画面も egui も描画もゲームのコードも知らず、ファイルを書かない。今は呼ぶ者がいず、第9段階の世界の書き出しが呼ぶ。設計は `_doc/設計/プレハブの実行用のデータ構造へのコンパイルの実装の設計.md` | blitz_asset_compiler・blitz_design・blitz_engine・blitz_math・blitz_model_editing_core・blitz_model_runtime_mesh・blitz_prefab_editing_core・thiserror 以外に依存しない |
| `crates/blitz_gltf_import` | glTF の取り込み(ネイティブ版エディターの層5のうち画面を持たない側。クレート名は裁定待ちの語)。glTF のバイト列(`.glb` と `.gltf`)と外部の参照の中身から、シーンのノードの木・継ぎ目をまとめたメッシュ・材質と画像の材料・知らせの列を作り、プレハブのコマンドへ組む。ファイルシステムにも画面にも描画にも触らない。モデル編集のコアとプレハブのコアは glTF を知らないままにする。設計は `_doc/設計/glTFの取り込みの実装の設計.md` | base64・blitz_design・blitz_editor_core・blitz_math・blitz_model_editing_core・blitz_prefab_editing_core・gltf・thiserror・urlencoding 以外に依存しない |
| `crates/blitz_render` | レンダーグラフ + リソースシステム。Vulkan の unsafe をここに封じ込め | 公開APIに ash の型を露出しない |
| `crates/blitz_running_world` | 動いている世界のクレート。ウインドウとイベントループを持たずに、1つのゲームの世界を、ストリーミング調停を含む資源の配線・描画束の台帳・時間進行の固定刻みの部分・視点の配線(カメラの追従)・天空・布とアニメーション時刻と一緒に1描画ずつ進め、描画の材料を貸す。ゲームの操作入力の蓄積(トレイト)と、起動引数の値の型(布の作り方・参照比較の題材の形・アニメーションのブレンド係数など)も持つ。ホスト(blitz_app。試遊ではエディターの再生)から呼ばれる(参照: `_doc/設計/試遊の境目の下ごしらえの実装の設計.md`) | unsafe禁止。blitz_appearance・blitz_audio・blitz_engine・blitz_game・blitz_math・blitz_render・blitz_scene_conversion・blitz_sim・blitz_world_execution・thiserror 以外に依存しない。winit・egui・blitz_display・blitz_app・具体のゲームのクレート・起動引数の読み取りを知らない |
| `crates/blitz_scene_conversion` | 描画の形式への変換(裁定待ちの語)。エンジンのシーンデータを、レンダラーの描画シーン素材と、アプリの台帳が受け取る登録(可視判定の材料とプリミティブ描画項目)へ写す。ゲームとエディターが同じ変換の関数を呼ぶ | unsafe禁止。blitz_design・blitz_engine・blitz_math・blitz_render・thiserror 以外に依存しない。カタログもファイルも起動引数も知らない。白リストは blitz_app の行に含まれる依存だけを書く |
| `crates/blitz_shader_spirv` | ビルド時に `shaders/` の Slang を SPIR-V へコンパイルするビルドスクリプトと、そのバイト列。実行時の処理を持たない | unsafe禁止。依存ゼロ。blitz_renderを知らない |
| `crates/blitz_sim` | 布・介入の数学とGPUバッファレイアウト | unsafe禁止。ashとblitz_renderに依存しない |
| `crates/blitz_world_execution` | 世界実行のクレート。ゲームの世界を作って固定刻みで進め、描画への供給を答える。`世界実行`・`ゲームの規則` とその入出力の型・ゲーム状態の台帳・世界の形のポート・プレイヤーカメラの配線・時間の値の型と刻み数を決める機構・ゲーム操作の適用の方式を持つ。ホスト(blitz_app やエディター)から呼ばれる(参照: 同設計) | unsafe禁止。blitz_design・blitz_engine・blitz_game・blitz_math・blitz_render・thiserror 以外に依存しない。winit・egui・blitz_display・blitz_app・具体のゲームのクレートを知らない |
| `crates/blitz_terrain_bake` | 地形のベイク(裁定待ちの語)。高さ格子と地表材質の重み格子から、詳細段つきの地面の描画対象と地表の面の問い合わせを作る。アセットコンパイラとエディターが同じ焼きの関数を呼ぶ | unsafe禁止。blitz_collision・blitz_engine・blitz_math・thiserror 以外に依存しない。ファイルも安定IDもアセットコンパイラのコンパイル係も知らない |

## ライブラリ採用方針

コードに責任を持つため、ライブラリの採用は抑制的に行う（React を使わず SengenUI を自作したのと同じスタンス）。

1. **迷ったら借りない。** エンジンの存在意義（レンダラー・リソース管理・同期・シミュレーション・シーン表現）は自作する。借りてよいのは「枯れた公開仕様の実装」と「基盤数学」だけ
2. **説明責任テスト。** 中身がどう動いているか説明できないライブラリは採用しない。採用時は本README に メリット・デメリット・採用理由・置換可能性 を書いてから使う
3. **境界に隔離。** 各ライブラリは特定クレートに閉じ、公開APIに型を漏らさない（ash の封じ込めと同じ扱い）。常に差し替え可能に保つ
4. **推移的依存も監視。** `cargo tree --workspace --edges normal` で依存の連鎖を確認する。2026-07-23時点のWindows向け通常依存グラフは85パッケージ版（自前7、外部78）である。外部依存が増える変更では増加理由と境界を再審査する
5. **「AIで再構築して超えられるか」の判定原理。** ライブラリの価値の源泉で分かれる:
   (a) 導出可能な数学（glam・レイアウト算法等）——AIは差分テスト（既存実装をオラクルにランダム入力で突き合わせ）を武器に再構築できる。やらない理由は能力でなく経済性で、計測が特化カーネル等の利益を示した時に置き換えでなく追加から始める
   (b) 蓄積された経験的知識（winitのOSの癖10年分等）——第一原理から導出不能で、実機での再発見でしか再獲得できない。最も置き換えにくい
   (c) 仕様の機械生成（ash）——再構築という概念自体が空（再生成するだけ）
   (d) エコシステムの合意（raw-window-handle等の規格クレート）——価値が技術でなく合意そのものにあるため、技術では超えられない（自作すると独自規格になり接続を失うだけ）。AIの知能はライブラリが存在しない層（レンダーグラフ・シミュレーション・介入モデル）に使う

## 利用ライブラリ（採用済み）

### log — 失敗と診断の共通の入力

| ライブラリ | 版 | 採用理由と制約 |
|---|---|---|
| log | 0.4.33 | エディターの失敗と診断を共通のマクロで受け、保存先の型を画面へ伝えずにファイルへ残すため。依存するのはblitz_log・blitz_editor・blitz_editor_view・blitz_editor_coreだけである。stdの機能はArcの受け手とset_boxed_loggerのために使う。 |

- メリット: 呼び出し側は保存先を知らず、受け手だけを差し替えられる。版は既存のCargo.lockにあるものを使う。
- デメリット: 受け手はプロセス全体で1つであり、登録は実行ファイルだけで行う。区間を表す診断は持たない。
- 差し替えコスト: 書き手を差し替える変更はblitz_logと起動時の配線に限る。新しい失敗を出す機能はlogのマクロを呼ぶだけでよい。

### arrayvec — 上限付きの可変長一覧

- 何か: 要素を入れ物自身の固定長配列に保持し、使用中の件数を管理するRustのライブラリである。
- メリット: 小さな一覧は、要素用のヒープ領域を確保せずに追加と読み出しを行える。
- デメリット: 一覧は空でも上限分の場所を持ち、上限を超える追加は失敗する。大きな上限は入れ物のサイズと移動の計算コストを増やす。
- 採用理由: オーナーは2026-10-04にPR #196での採用を承認した。blitz_render内部で、色の添付画像と布の読み書きのように上限が2件と確定する一覧に使う。上限が確定しない一覧と、大きな一覧は対象にしない。
- 置換可能性: 公開APIに型を出さず、Vulkanへ渡す境界はスライスを使う。固定長配列と件数、または容量を再利用するVecへ置き換えられる。

### ash — Vulkan 生バインディング
- 何か: Khronos の公式仕様レジストリ（vk.xml）から機械生成される、C API とほぼ 1:1 の薄い層
- メリット: Vulkan 仕様書・既存チュートリアルの知識がそのまま使える。機械生成の薄いバインディングなので「ライブラリ独自のバグ・独自の設計判断」がほぼ存在せず、責任の所在が Vulkan 仕様と自分のコードに限定される。コミュニティ（ash-rs）で長期保守され、Rust の本格 Vulkan 開発の標準
- デメリット: 全面 unsafe（安全網なし）。ドキュメントは実質 Vulkan 仕様書を読むことになる
- 採用理由: wgpu は WebGPU の共通部分集合に縛られ（バインドレス・メッシュシェーダー・マルチキュー等が制約）、vulkano は汎用安全化の実行時追跡コストと保守体制で不採用。安全性は自前の狭い型安全層で担保する方針のため、最薄の ash が最適
- 再構築判定: (c) 仕様の機械生成。vk.xml からの再生成にすぎず「超える」対象が存在しない。自作生成器で使う拡張だけに絞る余地はあるが、利益はコンパイル時間程度
- 差し替えコスト: 低〜中。unsafe 呼び出しは blitz_render 内部に封じ込め済みで上位層は不変。内部実装の機械的置換（数千行規模）にはなるが、差し替え先も同じ vk.xml から生成する以上実質同型になるため、差し替えの動機自体が発生しにくい

### ash-window — サーフェス生成の橋渡し
- 何か: raw-window-handle → VkSurfaceKHR 変換の数百行の小さなクレート（ash-rs 同一組織）
- メリット: OS別のサーフェス生成拡張（Win32/X11/Wayland/Metal）の定型コードを省く
- デメリット: 実質なし（小さすぎて壊れる場所がない）
- 採用理由: 自作しても同じコードを書くだけの定型のため借りる
- 再構築判定: (a) 寄りの定型実装。数時間で再現可能で、超える余地がそもそも無い
- 差し替えコスト: ほぼゼロ。呼び出しは初期化時の1箇所のみ。保守が止まったら即日内製化する

### winit — ウインドウとイベントループ
- 何か: Win32 の RegisterClass / CreateWindowEx / メッセージループ / WndProc 一式を OS 差異ごと抽象化した純 Rust ライブラリ。描画機能は持たない。rust-windowing 組織が保守し、Bevy 等の主要プロジェクトが依存する事実上の標準
- メリット: 生 Win32 自作で発生する unsafe FFI を回避（封じ込め設計の維持）。クロスプラットフォームが無償で付く。Raw Input も露出
- デメリット: コールバック型イベントループ（ApplicationHandler）の流儀を強制される。バージョン間の API 変更が歴史的に多い（0.28→0.30 で大改変）。日本語 IME まわりにプラットフォーム差の癖がある（ゲーム内チャット等を作る段で要検証）
- 採用理由: ウインドウ処理は性能と無関係で理論値志向の対象外。実績ある標準を使い、エンジン本体を `raw-window-handle` 境界で絶縁する
- 再構築判定: (b) 経験的知識。価値の本体は10年分のOSの癖（IME・DPI・マルチモニタ・メッセージポンプの版差）で、第一原理から導出不能。コードは書けても正しさは実機での再発見でしか再獲得できず、採用ライブラリ中で最も置き換えにくい
- 差し替えコスト: 中。触るのは blitz_app のみでエンジン本体は raw-window-handle 境界により不変（設計済み）。ただし生 Win32 への差し替えは Windows 限定化と、経験的知識の再獲得（実機で癖を踏み直す検証）のコストを伴う

### raw-window-handle — ウインドウハンドルの共通インターフェース
- 何か: ウインドウハンドル（HWND等）の受け渡し規約を定めた、ほぼトレイト定義のみのクレート。Rust グラフィックス生態系全体の共通規格
- メリット/デメリット: コードがほぼ無いため品質リスクも無い。規格そのもの
- 採用理由: winit と blitz_render の結合をこの規格だけにし、双方を差し替え可能に保つ要石
- 再構築判定: (d) エコシステムの合意。価値は技術でなく合意そのものにあり、自作すると独自規格になって生態系との接続を失うだけ。技術では超えられない
- 差し替えコスト: 差し替えの動機が定義上発生しない（これ自体が他を差し替え可能にする要石）。外すなら winit と ash-window を自前で直結する改修になるが、実コードはトレイト数個分

### glam — ゲーム数学（採用条件つき: 計算基盤としてのみ）
- 何か: Vec3 / Mat4 / Quat 等のゲーム向け線形代数。SIMD 最適化済み。Bevy 採用で Rust ゲーム開発の事実上の標準。f64 版の型（DVec3等）もあり大座標の扉とも整合
- メリット: 枯れた数学の高品質実装。API が小さく学習も検証も容易
- デメリット: **単位も座標系フレームも型で区別しない**（Unity の Vector3 と同じ欠陥。「この Vec3 の単位は何か・どの座標系か」が型から分からない）。汎用線形代数ライブラリではない（大行列・任意次元は対象外。意図的な設計）
- 採用理由と条件: SIMD計算の下請け（ALU）としてのみ採用する。**ドメイン語彙としては禁止**——ドメイン層は座標系フレームと単位を幻影型で付けた自作の値オブジェクト（`#[repr(transparent)]` でゼロコスト、コンパイル後はglam直書きと同一の機械語）で包み、生型に戻すのはGPU境界のみ。`参照: .claude/規約/コード/型と誤り.md 数学DDD`。先行実例はServoのeuclid（幻影型で単位・空間を区別したジオメトリ型）。完全な次元代数が要る場合はuom（型レベル次元解析）を審査するが、当面はフレーム型 + 長さ・時間・角度の部分集合を自作する
- 再構築判定: (a) 導出可能な数学。差分テスト（glam をオラクルにランダム入力で突き合わせ）で数日級で再構築可能。ただし型設計の上位互換はラッパー層で奪取済み、特化カーネル（SoA・ワイド演算）は置き換えでなく追加のため、現時点の再実装利益はゼロ。引き金は計測
- 差し替えコスト: 低（数学DDD採用後）。ドメイン層は値オブジェクト越しにしか触れないため、差し替えは値オブジェクトの内部実装（数百行）に局所化される。GPU境界のメモリレイアウト互換（repr(transparent) の中身）のみ注意

### gltf — glTF 2.0 パーサ（M3で採用）
- 何か: Khronos の公開仕様 glTF 2.0 のパーサ。シーン階層・メッシュアクセサ・マテリアル参照を型付きで読める。rust-windowing 系と並ぶ gltf-rs 組織が保守
- メリット: 仕様準拠の検証込みパース。アクセサのバイト解釈（ストライド・型変換）という地味に間違えやすい部分を吸収する
- デメリット: json 等の推移的依存が付く。glTF 拡張の網羅は過剰装備
- 採用理由: 使う部分集合だけの自作パーサと比較し、M3時点では階層・アクセサ・マテリアル参照の正確な網羅コストが自作の利益を上回る。OW1でglTFパースを`blitz_asset_compiler`へ移し、実行時のアプリとエンジンから分離した
- 再構築判定: (a/c) 公開仕様の実装。差分テストで再構築可能だが経済性なし
- 差し替えコスト: 低。安定ID境界により`blitz_asset_compiler`へ局所化し、公開APIにgltfの型を露出しない
- 制約: `blitz_asset_compiler`と`blitz_gltf_import`だけが依存する。`blitz_gltf_import`は`gltf::import_slice`を使わず、`Gltf::from_slice`と`Primitive::reader`で読む(画像を寸法の確認の前に全部復号せず、外部の参照を呼び出し側が渡せるようにするため)
- 機能: 既定に加えて`extras`を有効にする（部品カタログの段1で追加）。この機能は**新しいクレートを1つも足さない**。`gltf/extras`は`gltf-json/extras`へ委譲するだけであり、`gltf-json`は`serde_json`を機能に関わらず無条件で依存している。機能が変えるのは型別名1つで、`Extras`が空の構造体から`Option<Box<RawValue>>`になる。有効にしないと接合点のextrasが読めない（参照: `_doc/設計/部品カタログと接合点.md`「実地で確かめた事実」）

### base64 — data: の URI の復号(glTF の取り込みで採用)

- 何か: base64 の符号化と復号の標準的なライブラリ
- メリット: **依存の木に増えるクレートが無い。** `gltf` が既定の機能 `import` で別の版(0.13.1)を引いており、Cargo.lock に 0.22.1 も既にある
- デメリット: 版が2つ入る(gltf が引く 0.13.1 と、このクレートが使う 0.22.1)
- 採用理由: `.gltf` の中の buffer と画像は `data:` の URI として base64 で埋め込まれることがある。復号を自作すると、仕様の端(パディング・不正な文字)の誤りを書き直すことになる
- 再構築判定: (a) 公開仕様の実装。再構築の経済性なし
- 差し替えコスト: 低。使うのは `blitz_gltf_import` の `data:` の URI の復号の1か所だけである
- 制約: `blitz_gltf_import` だけが依存する

### urlencoding — URI の % の符号化を戻す(glTF の取り込みで採用)

- 何か: URL の % の符号化の復号と符号化の小さなライブラリ
- メリット: **依存の木に増えるクレートが無い。** `gltf` が既定の機能 `import` で同じ版(2.1.3)を引いている
- デメリット: 無し(機能は復号と符号化の2つだけ)
- 採用理由: glTF の外部の参照は URI で書かれ、空白などが `%20` のように符号化される。呼び出し側が相対パスの表記でファイルを読めるよう、符号化を戻した表記を返す
- 再構築判定: (a) 公開仕様の実装。再構築の経済性なし
- 差し替えコスト: 低。使うのは `blitz_gltf_import` の外部の参照の相対パスの表記を作る1か所だけである
- 制約: `blitz_gltf_import` だけが依存する

### image — 画像デコード（M3で採用、機能を絞る）
- 何か: Rust 標準の画像デコードライブラリ。**default-features を無効化し png / jpeg のみ有効**
- メリット: 枯れたフォーマット仕様実装。エコシステム標準で説明責任テスト通過
- デメリット: 全機能有効だと依存が重い（採用条件の機能絞りで対処）
- 採用理由: glTF のテクスチャ実体は png / jpeg が大半。個別デコーダ（zune系）との比較は「依存2つ vs 1つ + 標準度」で image 側に軍配。デコード層に局所化されるため、重量が問題化したら個別デコーダへ置換する
- 再構築判定: (a) フォーマット仕様の実装 + SIMD蓄積。再構築の経済性なし
- 差し替えコスト: 低。`blitz_asset_compiler`のデコード関数と、`blitz_model_editing_core`の画像の復号と保存の符号化(モデル編集の道具のテクスチャ。`_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4)と、`blitz_editor_dev` の再生の台本がゲームビューの絵を PNG に符号化する1関数(`crates/blitz_editor_dev/src/再生の台本def/書き出し待ちの絵def.rs`。開発用の実行ファイルだけで、配るエディターには入らない)の3か所に閉じる

### egui + egui-winit — 開発用UI（M5で採用。本番UIとは別系統）
- 何か: 即時モードUIライブラリ（egui）と winit イベント統合（egui-winit）
- メリット: 計測表示・デバッグ操作のUIを数行で作れる。Rustの開発用UIの事実上の標準
- デメリット: 見た目・レイアウトの自由度は低い（開発用途では問題にならない）
- 採用理由と条件: 開発用UI専用（本番ゲームUIはリテインドモードで別系統、長期フェーズ計画参照）。本番コードに入らないため責任基準を緩める。**egui の依存は blitz_app と、開発用の実行ファイル blitz_app_dev と、ゲームとエディターが共有するアプリのウインドウのクレート blitz_display と、エディター基盤の画面 blitz_editor_view と、エンジンの共有DLL blitz_engine_shared と、ホストの部品 blitz_game_host と、ミュシャ風の装飾を egui の図形へ変える blitz_art_nouveau_ornament_egui と、UI のカタログの実行ファイル blitz_editor_ui_catalog(画面の描画の署名が受ける egui の本体の型だけ)に閉じ、egui-winit を直接使うのは blitz_display(と、依存を再公開するだけの blitz_engine_shared)だけであり、blitz_render は egui を知らない**——レンダラーは自前のUI描画語彙（2D頂点・テクスチャID・シザー）を公開し、egui出力からの変換は blitz_display のアプリのウインドウが行う。blitz_art_nouveau_ornament_egui が公開の入口で egui の図形を返すのは、その使い手が egui で組むエディターの画面だけだからである
- 再構築判定: (a)寄り。差し替え自由（開発用UIは書き捨て可能。レンダラー側のUI描画語彙は egui 非依存のため、UIライブラリを替えても blitz_render は不変）
- 差し替えコスト: 低。blitz_display のアプリのウインドウの変換層のみ
- egui-winit の機能: 既定の機能を外し、`clipboard` だけを有効にする。`clipboard` が無いと、egui-winit はコピーした文をアプリの中の文字列に置くだけで、OS のクリップボードへ渡さない。エディターの利用者が、お知らせ欄の失敗の文などをほかのアプリへ貼るために要る(`_doc/設計/ネイティブ版エディターの使い方.md` の「6.5 お知らせ欄」)。`clipboard` は arboard(Windows と macOS と X11 の OS のクリップボードを読み書きするライブラリ)と smithay-clipboard(Wayland 用)を推移的な依存として引き込む。arboard の画像を扱う機能(tiff などの画像の符号化)も egui-winit が有効にするため、こちらからは外せない
- 読み上げ対応(AccessKit): egui-winit の機能 `accesskit` を、blitz_display の機能 `読み上げ対応` が有効にする。ワークスペースの宣言の機能一覧(`clipboard` だけ)は変えない。何か: 画面の読み上げの道具が使う OS の標準の仕組み(Windows では UI Automation)へ、画面の部品の名前・種類・矩形を出すライブラリ(accesskit と accesskit_winit。Windows では accesskit_windows と accesskit_consumer を推移的に引き込む)。採用理由: 撮影の道具(`scripts/パネルの場面を撮る.py`)が押す所を、画面の座標でなく部品の名前で探せるようにするため(大河 issue #628)。エディターの実行ファイルは機能を有効にして組むが、読み上げ対応を使うのは、起動の引数 `--project <フォルダー> --読み上げ対応` を渡したときだけである。ゲーム(blitz_app)は機能を有効にしないので、blitz_app だけを組むときの依存の木に accesskit が入らない(ワークスペース全体を1回で組むと、同じ組み立ての中の機能が合わさって入る。確かめは `cargo tree -p blitz_app`)。デメリット: 使う起動では、OS の UI Automation から問い合わせが来たあと、egui が毎フレーム木を作る費用が掛かる(まだ測っていない。使わない起動は、egui が問い合わせを受けるまで木を作らないので、費用が変わらない)。再構築判定: (a) OS の標準の仕組みの実装。自前で作る経済性がない。差し替えコスト: 低。blitz_display の機能 `読み上げ対応` の中と、エディターが出来事を渡す1か所に閉じる

### thiserror — 型付きエラー定義
- 何か: エラー enum に Display / Error 実装を導出する proc-macro。作者は dtolnay（serde / syn の作者。Rust で最も信頼される保守者の一人）
- メリット: 定型実装の削減。実行時コストゼロ（コンパイル時のコード生成のみ）
- デメリット: proc-macro のためコンパイル時間に寄与（syn 依存）
- 採用理由: 層ごとの判別可能なエラー型という規約（`.claude/規約/コード/型と誤り.md`）の記述コストを下げる
- 再構築判定: (a) 定型コード生成。超える対象が無く、価値は記述コストの削減のみ
- 差し替えコスト: ほぼゼロ。derive を外して同等の impl を手書きするだけの機械的作業。proc-macro のコンパイル時間が問題化した時点で外してよい

### rayon — データ並列（大規模世界の生成で採用）

- 何か: 逐次のイテレータを並列イテレータへ置き換えるだけでスレッド分割を行うデータ並列ライブラリ。仕事の横取り(手の空いたスレッドが他のスレッドの仕事を取る)方式のスレッドプールを内側に持つ
- メリット: 逐次の`iter()`を`par_iter()`へ替えるだけで済み、呼び出し側の構造を変えない。実行の順序が結果へ影響しない工程では、並列化が生成物のバイト列を1バイトも変えない
- デメリット: 内部にスレッドプールを持つため、開発ツールの外(実行時のエンジン)へ持ち込むとフレームの進行と競合しうる。依存する先はアセットコンパイラの層だけに閉じる
- 採用理由: 8,000チャンクの世界の生成とコンパイルはチャンクごとに独立で、1つの結果が他の結果へ影響しない。自作のスレッド分割は仕事の横取りの実装がそのまま要件になり、得られるものが同じである
- 再構築判定: (a) 導出可能な並列化。仕事の横取りの待ち行列は書けるが、超える余地は無く、価値は実装と検査の手間の削減のみ
- 差し替えコスト: 低。使うのはblitz_asset_compilerの生成の工程と、blitz_chunk_editing_viewの頂点の焼き直しだけであり、`par_iter()`を`iter()`へ戻せば逐次に戻る。実行時のエンジンとblitz_appは依存しない
- エディターでの採用理由(2026-10-08 追加): ブラシが4つのチャンクの角を押すと、描画のたびに4つのチャンクの頂点を焼き直す(1チャンク約0.74ミリ秒、4つで約2.9ミリ秒)。チャンクごとの焼き直しは互いに独立で、作業領域もチャンクごとに持つため、並べて焼くと描画1回の焼く時間の中央値が約0.86ミリ秒に縮んだ。レンダラーへ渡す工程はスレッドをまたがず、焼き終えた後に1つずつ行う

### serde_json — 接合点のextrasの解読（部品カタログの段1で採用）

- 何か: JSONの読み書きを行うライブラリ。ここで使うのは、値を`Value`として読む口だけである
- メリット: **依存の木に増えるものが1つも無い。** `gltf-json`が機能`raw_value`つきで無条件に依存しているため、直接依存へ足しても新しい取得もビルド単位も発生しない
- デメリット: 導出マクロ(`derive`)を使うと、検証を通らない値がそのまま型の中へ座る形を誘う
- 採用理由: 部品の接合点はglTFの`extras`にJSONとして載っており、`gltf`が返すのは生のJSON文字列である。解くには解析器が要る。自作すると、UTF-8とエスケープと数値の解析を書き直すことになり、日本語のキーを使う設計と相性が悪い。**導出マクロは使わず、`Value`として受けて型ガードで絞る**（外部境界はunknownで受ける、のRust版）
- 再構築判定: (a/c) 公開仕様の実装。書けるが超える余地は無い
- 差し替えコスト: 低。使うのは`blitz_asset_compiler`の接合点の読みの1箇所だけである
- xtask での用途(追加): `cargo xtask playtest-build` が読む cargo の JSON の出力の解析と、`cargo xtask conform` が工程ごとの所要時間を1行ずつ書き足す履歴(`conform の時間.jsonl`)の書き出し。どちらも `Value` で受け渡し、導出マクロは使わない
- 制約: `blitz_asset_compiler`と、`xtask`(`cargo xtask playtest-build`が cargo の `--message-format json` の出力を `Value` で読むためだけに使い、導出マクロは使わない)だけが依存する

### crossterm — 端末の生モード制御とキー入力読み取り（`cargo xtask menu`で採用）

- 何か: 端末の生モード（raw mode）切り替え・カーソル移動・画面消去・キー入力イベント読み取りをクロスプラットフォームに抽象化する純Rustライブラリ。Windows Console API と Unix の termios/VT100を両方吸収する
- メリット: 番号入力に加えて矢印キー・ページ送りでコマンドを選べる対話メニューは、端末の生モード制御なしには作れない。Windows/Unix双方のキー入力APIの差異を1つの`KeyEvent`型へ吸収する
- デメリット: xtaskはこれまで外部クレートへ依存しない設計だったが、対話メニューという新しい要求により初めて外部依存を持つ。依存はxtaskだけに閉じ、blitz_app等のエンジン側は知らない
- 採用理由: 生のWin32コンソールAPI直叩きはunsafe FFIを伴い、xtaskは`#![forbid(unsafe_code)]`相当の単純さを保ちたい。広く使われているクロスプラットフォーム端末制御ライブラリの中で、依存が薄く（ANSIエスケープシーケンスの組み立てが主体）、機能を必要な範囲（生モード・カーソル移動・画面消去・キー入力）だけ使える
- 再構築判定: (b)寄り。Windows Console APIとUnix termios双方の癖（ANSIエスケープの解釈違い・キー入力イベントの粒度差）を吸収した経験的知識であり、第一原理から導出はできるが実機での再発見コストが高い
- 差し替えコスト: 低。使うのは`xtask/src/コマンドui/menu`配下の端末制御を持つ1つの型（`端末セッション`）だけに閉じており、他のxtaskコマンドはcrosstermを知らない
- 制約: `xtask`だけが依存する

### ctrlc — Ctrl+Cの捕捉（`cargo xtask editor`で採用）

- 何か: Ctrl+Cによる割り込みを捕らえ、指定した処理を走らせる小さなクロスプラットフォームライブラリ。WindowsではWin32の`SetConsoleCtrlHandler`を登録し、Unixでは`SIGINT`のハンドラを置く。どちらも受け取った合図を専用スレッドへ渡し、そのスレッドが利用側の処理を呼ぶ
- メリット: `cargo xtask editor`がCtrl+Cで止められたとき、起動した編集サーバーと開発サーバーの木を終わらせてから終われる。これが無いとxtaskだけが消え、開発サーバー(vite)が待ち受け口を掴んだまま残って次の起動が番号の衝突で落ちる
- デメリット: 割り込みの処理は別スレッドで走るため、終わらせる対象を`Child`でなくプロセス番号で共有する必要がある。またプロセスが強制終了(`TerminateProcess`)された場合はハンドラ自体が走らないため、この手段では守れない
- 採用理由: 標準ライブラリに割り込みを捕らえる口が無い。自作すると`SetConsoleCtrlHandler`へのunsafeなFFIを書くことになり、xtaskを`#![forbid(unsafe_code)]`相当の単純さに保つ方針と衝突する。crosstermを採用したときと同じ理由であり、同じ判断を引き継ぐ
- 再構築判定: (a/b) OSの割り込みAPIの薄い包み。書けるが超える余地は無く、Windows/Unix双方の合図の届き方の癖を再発見する費用だけがかかる
- 差し替えコスト: 低。使うのは`xtask/src/editor/interrupt.rs`の1箇所だけで、他のxtaskコマンドはctrlcを知らない
- 制約: `xtask`だけが依存する

### win32job — 親の強制終了で子孫を道連れにする（`cargo xtask editor`で採用）

- 何か: Windowsの仕事の束（Job Object。複数のプロセスを1つの束にまとめ、束に制限をかけるOSの仕組み）を安全に扱う小さなライブラリ。束を作る・制限を設定する・プロセスを束へ入れる、の3つのWin32呼び出しだけを包む
- メリット: 束に「取っ手が全て閉じたら中のプロセスを終わらせる」制限（`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`）をかけると、後始末の処理をOSが肩代わりする。`cargo xtask editor`が強制終了（`TerminateProcess`）されても、OSが取っ手を閉じた時点で編集サーバーと開発サーバーが終わる。Ctrl+Cの捕捉も通常の終了もこの止め方には届かず、実測で両方が残ることを確かめている
- デメリット: 推移的依存が11パッケージ増える（`win32job`本体と`windows` 0.61系の10パッケージ。うち`windows-implement`と`windows-interface`は手続きマクロであり、コンパイル時間へ寄与する）。同じ役割の`process-wrap`も同じ`windows`系を引くうえに`tracing`・`nix`・`futures`まで引くため、依存の増加が最も小さい選択がこれである
- 採用理由: 自作すると`CreateJobObjectW`・`SetInformationJobObject`・`AssignProcessToJobObject`へのunsafeなFFIを書くことになり、unsafeを`blitz_render`の実装内部だけに限る規約（`.claude/規約/コード/型と誤り.md` の「unsafe の規律」）を道具の側で破る。crosstermとctrlcを採用したときと同じ理由であり、同じ判断を引き継ぐ
- 再構築判定: (a/c) OSのAPIの薄い包み。3つの呼び出しの直訳であり超える余地は無い
- 差し替えコスト: 低。使うのは`xtask/src/editor/親と道連れの強制終了.rs`の1つの型だけで、他のxtaskコマンドはwin32jobを知らない
- 制約: `xtask`だけが、しかもWindows向けのビルドでだけ依存する（`[target.'cfg(windows)'.dependencies]`）

### serde + serde_json — 編集資源と生成カタログの直列化（ゲーム開発用エディター段1・第3段階で採用）

- 何か: Rustのデータ構造をJSON等へ直列化・逆直列化する事実上の標準ライブラリ一式
- メリット: 型からの導出（derive）で直列化コードを書かずに済む。ts-rsがserdeの型情報を読んでTypeScript契約を生成するため、この2つは不可分
- デメリット: derive proc-macroのぶんコンパイル時間へ寄与する
- 採用理由: `プロジェクト保管庫`（段2）とts-rs契約生成の両方がserdeの型情報を前提にする。第3段階ではblitz_asset_compilerが建物定義の正本から版付きの建物外形カタログを生成するため、同じ直列化契約を使う。ネイティブ版エディターは、パネルの並べ方(SengenEgui の `パネルの並べ方` が serde で書ける)とシーンビューごとのカメラの向きと距離を、利用者ごとの設定のファイル(JSON)へ保存して読み戻す。JSONの利用はオフラインの生成と編集サーバーの境界と、エディターの起動と終了のときの設定のファイルに閉じ、実行時の描画経路へ持ち込まない
- 再構築判定: (a) 定型コード生成。超える対象が無く、価値は記述コストの削減のみ
- 差し替えコスト: 低。利用箇所は`editor_server`の編集資源境界と`blitz_asset_compiler`の生成カタログ境界と、`blitz_editor`の利用者ごとの設定の保存の形(`エディターの利用者ごとの設定def/設定の保存の形def.rs`)に閉じている
- 制約: `editor_server`と`blitz_asset_compiler`と、ネイティブ版エディターの`blitz_editor`(serde・serde_json)と`blitz_editor_view`(serde。パネルの番号を並べ方と一緒に保存するため)だけが依存する

### axum + tower + tower-http — 編集サーバーのHTTP層（ゲーム開発用エディター段1で採用）

- 何か: tokio上のHTTPフレームワーク(axum)と、そのミドルウェア基盤(tower)、静的ファイル配信等の既製ミドルウェア(tower-http)。GameScriptingTheoryのeditor_serverで先行採用済み
- メリット: ルーティング・状態注入・静的配信という定型のHTTPサーバー実装を自作せずに済む。tower::Serviceトレイトの上に薄い独自層（経路正規化アプリ）を重ねられるため、非ASCII経路のパーセント符号化という実地の落とし穴だけを自前で解決すればよい
- デメリット: HTTP・非同期ランタイムという、このエンジンが本来関わらない関心事の依存が増える。ただし editor_server はエンジン本体から独立したブラウザ用ツールであり、blitz_*クレートはこれらを一切知らない
- 採用理由: ブラウザ向けの開発ツールサーバーを自作のHTTP実装で書く利益が無い（枯れた仕様の実装であり、このエンジンの存在意義に関わらない）。GameScriptingTheoryで既に同じ構成が動いており、実装形を引き写せる
- 再構築判定: (a) 導出可能な定型実装。HTTP/1.1というよく仕様化されたプロトコルの実装であり、自作の利益がない
- 差し替えコスト: 低〜中。依存は`editor_server`クレート1つに閉じ、公開APIは`経路正規化アプリ::fromサーバー状態の経路一覧`等のこのクレートの語彙だけを出す
- 制約: `editor_server`と、エディターの実行ファイルの中で動くWebゲートウェイの`blitz_editor_gateway`だけが依存する。`blitz_editor_gateway`だけが axum の機能 `ws` を足す(次の項)。`blitz_editor_gateway`は tower-http の機能 `fs` の `ServeFile` で、実行ファイルの隣の Web の画面フォルダー(`editor_browser`)のファイルを配る(エディターのWeb配信基盤の第2段)。tower には直接依存しない

### axum の ws の機能 — 変更の通知の WebSocket（エディターのWeb配信基盤の段1で採用）

- 何か: axum の機能 `ws`。axum の入口(ハンドラー)で、HTTP の接続を WebSocket へ切り替える `WebSocketUpgrade` を使えるようにする。内部で `tokio-tungstenite` と、その切り替えの合意に使う `sha1` と `base64` を引く
- メリット: ブラウザへ、編集ファイルの変更と起動の印を、ブラウザからの問い合わせなしに送れる(スマホと PC の複数の画面が同じ編集ファイルを見る)。自作の WebSocket の実装(合意の鍵の計算・枠の組み立て・切断の扱い)を持たずに済む
- デメリット: 依存の木に `tokio-tungstenite`・`tungstenite`・`sha1`・`base64` などが増える。接続を保つためゲートウェイを止めるとき、実行時を閉じて接続を切る必要がある
- 採用理由: 設計正本の判断で、変更の通知は WebSocket と決めた(`_doc/設計/エディターのWeb配信基盤.md`)。axum を使う以上、同じ作者の機能を足すのが差し替えの費用が最も低い
- 再構築判定: (a) 導出可能な定型実装。WebSocket(RFC 6455)の枠と切り替えの合意はよく仕様化されている
- 差し替えコスト: 低。使うのは `blitz_editor_gateway` の変更の通知の入口1か所だけで、型は axum の `WebSocketUpgrade` と `Message` に閉じる
- 制約: 機能 `ws` を足してよいのは `blitz_editor_gateway` だけである。試験の WebSocket の利用者は、外部のクレートを足さず、標準ライブラリの TcpStream で切り替えの要求を手で書く

### tokio — 非同期ランタイム（ゲーム開発用エディター段1で採用）

- 何か: axumが要求する非同期ランタイム。Rustの非同期エコシステムの事実上の標準
- メリット: axumの実行に必須。マルチスレッドランタイムが1リクエストごとの並行処理を素直に扱える
- デメリット: このエンジンの本体（blitz_app等）はフレームループを自前で持ちtokioを使わないため、editor_serverだけが持つ独立した実行モデルになる
- 採用理由: axumを使う以上必須
- 再構築判定: (b)寄り。非同期I/Oのスケジューリングという経験的知識の蓄積があるが、editor_serverの用途では自作する動機が無い
- 差し替えコスト: 低。`editor_server`と`blitz_editor_gateway`が依存し、`blitz_editor`は sync の2つの型だけを使う
- 制約: `editor_server`と`blitz_editor_gateway`が依存する。エディターの実行ファイル`blitz_editor`は、イベントループから返事(oneshot)と変更の通知(broadcast)を送るために機能 `sync` だけを使う。機能 `sync`(変更の通知の broadcast と、返事を1回だけ返す oneshot)は、Webゲートウェイの変更の通知の配りと要求の届け先のために、ワークスペースの宣言へ足した(エディターのWeb配信基盤の段1)。`blitz_editor_gateway`の実行時は、ゲートウェイを起動するスレッド1本が自分で持ち、エディターのイベントループとは別である

### ts-rs — Rust型からTypeScript型契約の生成（ゲーム開発用エディター段1で採用）

- 何か: Rustの型定義からTypeScriptの型宣言を生成するderiveマクロ
- メリット: 編集資源の型契約をRust側1箇所を正本にでき、TypeScript側の写しを手で書いて食い違わせる二重管理を防ぐ。GameScriptingTheoryの`sprite_cut`・`editor_server`で先行採用済みの「鮮度検査テスト」様式をそのまま引き写せる
- デメリット: 生成結果の型の書式（プロパティの並び順・オブジェクト型の書き方）がライブラリ任せになる
- 採用理由: 判断1（操作コマンドはTS側1実装）・判断2（永続化境界）を支える型契約の正本をRust側に置くという設計判断（`_doc/設計/ゲーム開発用エディター基盤.md`）に必須
- 再構築判定: (a) 導出可能な定型変換。型情報からの機械的な文字列生成であり、自作の動機が薄い
- 差し替えコスト: 低。`editor_server`の`typescript`フィーチャの中に閉じ、既定ビルドでは依存しない（`optional = true`）
- 制約: `editor_server`と、Web の契約の`blitz_editor_web_core`と、仕様編集の道具の通信の変換の`blitz_spec_editing_web`と、物語編集の道具の通信の変換の`blitz_story_editing_web`と、人物定義の道具の通信の変換の`blitz_person_editing_web`だけが依存する（どれも`typescript`フィーチャのみ）。後の4つはエディターのWeb配信基盤の第2段(`blitz_spec_editing_web`は第4段、`blitz_story_editing_web`は第3段前半、`blitz_person_editing_web`は人物定義の編集の道具)で足し、ブラウザ(`editor_browser`)が使う型を、`TypeScriptの本文`で組み立てて標準出力へ出し、`cargo xtask browser-contract-export`が`editor_browser/src/生成/`の下へ書く(コミットしない生成物であり、コード健康診断の標準列とブラウザ側のビルドの前に書き直す)。エディターの実行ファイルとインストーラーには入らない

### graphite — 型付きのグラフの記述言語（Issue #187 の作業Cで採用を決め、依存は作業G1で入れた）

- 何か: ノードの種別・役割名の付いたエッジ・多重度の制約を持つグラフを、Rustの型と所有権に乗せて書く手続きマクロとランタイム。schemaを宣言すると、生成器（`cargo graphite generate`）がそのグラフの公開APIを生成物として書き出し、生成物はGitで管理する。オーナーのリポジトリ（`megaDenryu/Graphite`）であり、crates.ioへは未公開のためgit依存として取り込む
- メリット: 型付きのグラフをRustの型で検査する。存在しないノードの種別や役割を指すエッジはコンパイルで落ち、多重度の制約は組み立ての凍結時に1度に検査される。完成したグラフは構造を変えられず、値の書き換えだけを許す
- デメリット: 生成物が長い（仮の1schemaで生成物のコードの行が714行）。生成物は1ファイル100行の原則を満たさないため、生成物を行数・宣言の説明の注釈・参照パスの実在の3検査から外した（`.claude/規約/コード/分割.md` の「ファイル・関数の分割」）。生成物の本文が生成器の出力と一致しているかは `cargo xtask conform` では確かめられず、`cargo graphite generate --check` が確かめる（`cargo xtask verify` の `graphite-check` の段が走らせる）
- 採用理由: Escaの地点と経路の表現に使う。地点をノード、経路をエッジとして書け、型付きのグラフをRustの型で検査できる。封鎖と開通はエッジの積み荷を書き換えず、閉じている経路の集合を持つ別の状態で表す（`_doc/設計/Esca/設計正本.md` 5節）。オーナーのリポジトリであり、足りない機能はGraphite側へissueを出して直せる
- 再構築判定: (a) 導出可能な仕組み。ただし価値の本体はこのリポジトリの外で育てるDSLそのものであり、Blitzdrache0の中へ写す利益が無い
- 差し替えコスト: 低〜中。使うのはゲームのロジック層（最初は`blitz_esca`）だけであり、ゲームエンジンの内側の基盤には積極的には適用しない（Issue #187 のオーナーの方針）
- 制約: 依存の白リストは`blitz_esca`だけに許す

### sengen_egui — エディターの画面を宣言的に組む（ネイティブ版エディターの手順(9)で採用）

- 何か: eguiの上で、画面の構造を毎フレーム組み直す値（ノード）として宣言的に書くためのRustのライブラリ。操作は応答として集めて描画の後でまとめて状態へ適用し、装飾はスタイルの名前付き定数として構造から分ける。テーマの適用と、OSに入っている日本語フォントの設定も持つ。オーナーのリポジトリ（`megaDenryu/SengenEgui`）であり、crates.ioへは未公開のためgit依存として `rev` でコミットを固定して取り込む
- メリット: 画面のコードが素のeguiを呼ばずに済み、画面の書き方がリポジトリをまたいで揃う。足りない部品はSengenEguiの側へ足して直せる（`_doc/設計/ネイティブ版エディター基盤.md`「判断7」）。依存はeguiと、SVG のアイコンを描く resvg である(SengenEgui の 1641a19 から必須。resvg・usvg・kurbo など15個のクレートが依存の木に増える。Blitzdrache0 は SVG のアイコンを使わないが、ビルドには毎回入る)
- デメリット: eguiのマイナー版をSengenEguiの版と揃え続ける必要がある。揃わないとeguiが2つ入り、型が合わずにビルドが落ちる。版を上げるときは、SengenEguiの側を先に上げてから、このリポジトリの egui と `rev` を同じコミットで上げる
- 採用理由: ネイティブ版エディターの画面を、エンジンのウインドウとVulkanの描画の上に宣言的に組むため（`_doc/設計/ゲーム制作アーキテクチャ.md` の判断8）。導入の手順は SengenEgui の `docs/他のリポジトリで使う.md` に従う
- 再構築判定: (a) 導出可能な仕組み。ただし価値の本体はこのリポジトリの外で育てる宣言的UIの部品集そのものであり、Blitzdrache0の中へ写す利益が無い
- 差し替えコスト: 低〜中。使うのはエディターの実行ファイルとエディター基盤の画面のクレート(blitz_editor_view)であり、道具の画面がパネルを持つときに道具の画面も使う。UI のカタログの実行ファイル(blitz_editor_ui_catalog)も、エディターの部品を並べるために使う。ゲームの実行ファイルと共有の層は知らない
- 制約: 依存の白リストは`blitz_editor`・`blitz_editor_view`・`blitz_chunk_editing_view`・`blitz_timeline_editing_view`・`blitz_model_editing_view`・`blitz_editor_ui_catalog`の6つだけに許す。共有の層（`blitz_display` など）の白リストには書かない（`_doc/設計/ネイティブ版エディター基盤.md`「判断10」）

### rfd — OS 標準のファイル選択と確認の画面（ネイティブ版エディターの PR #223 のタスク3で採用）

- 何か: OS 標準の「ファイルを開く」「名前を付けて保存」の画面と、メッセージの画面(はい・いいえ・キャンセル)を出す Rust のライブラリ。Windows では OS の共通ダイアログとメッセージボックスを呼ぶ
- メリット: 保存先と文書を OS 標準の画面で選べる。利用者は見慣れた画面で、最近使った場所やネットワークの場所を使える。自作すると、フォルダ一覧の画面と OS ごとの癖を作ることになる
- デメリット: 画面を出している間、同期の呼び出しは呼び出したスレッド(エディターのイベントループのスレッド)を止める。Windows で確認の画面の3つの選択肢に「保存して閉じる」などの文言を出すには、機能 `common-controls-v6` と実行ファイルの共通コントロール6版のマニフェストが要るため、今は文言を出さず、はい・いいえ・キャンセルの意味を説明の文に書く。親のウインドウを渡すときは `raw-window-handle` の版を揃える(今は渡していない)
- 採用理由: 標準ライブラリにファイル選択の画面が無い。自作は OS ごとの経験的知識(ダイアログの癖)の再発見になる(判断基準5の(b))。ネイティブ版エディターが保存先を利用者に選ばせるために必要である(`_doc/設計/ネイティブ版エディター基盤.md`「判断19」)
- 再構築判定: (b) OSの画面の癖の蓄積
- 差し替えコスト: 低。使うのは層4のエディター基盤の画面のクレート(blitz_editor_view)の `ファイルの選び方` の1か所だけで、他の層は rfd を知らない
- 制約: 依存の白リストは層4のエディター基盤の画面のクレート(blitz_editor_view)だけに許す。層3・層5のコア・層7・共有の層・ゲームの実行ファイルには許さない

### winresource — 実行ファイルへのアイコンの埋め込み（ネイティブ版エディターのアプリのアイコンで採用）

- 何か: ビルドスクリプトから Windows のリソースの定義(rc ファイル)を書き、Windows SDK の rc.exe(GNU の道具なら windres)で組み立てて、実行ファイルへリンクさせる Rust のライブラリ。winres の後継として保守されている
- メリット: ビルドスクリプトの数行で、アイコンを決まった番号のリソースとして埋め込める。rc ファイルを手で書いてリポジトリに置く必要が無く、Rust のコードの中ではアイコンのファイルの名前をビルドスクリプトの1か所だけに持てる(ほかにはインストーラーの定義が setup.exe のアイコンとして名指す)。既定機能の toml(`Cargo.toml` のメタデータを読む機能)を切ると、依存の木に増えるのは version_check だけである
- デメリット: Windows 向けのビルドに Windows SDK の rc.exe が要る(Visual Studio の C++ の道具を入れると入る)。成果物へは入らない組み立て用の依存であるため、依存の白リストの検査は数えず、採否はここに書いた採用審査とワークスペースの依存の機能台帳が持つ
- 採用理由: エクスプローラー・ショートカット・タスクバーに出るアイコンは、実行ファイルの中のリソースからしか出せない。エディターのウインドウのタイトルバーとタスクバーのアイコンも、winit の `Icon::from_resource` で同じリソースから読むため、画像の復号の依存を足さずに済む。比べた embed-resource は、rc ファイルを自分で書いて置く形であり、アイコンのファイルの名前を rc ファイルとビルドスクリプトの2か所に持つことになるうえ、依存が cc・toml・vswhom などへ広がる
- 再構築判定: (b) Windows SDK の道具の探し方(rc.exe の場所は SDK の版ごとに違う)という経験的知識の蓄積。rc ファイルの書式そのものは単純である
- 差し替えコスト: 低。使うのは `crates/blitz_editor/build.rs` の1か所だけであり、外すなら rc ファイルを書いて rc.exe を呼ぶ処理を自前で書くか、embed-resource へ移す
- 制約: 組み立て用の依存として `blitz_editor` だけが使う。成果物の依存には書かない

### qrcode — QR コードの升目の生成（ネイティブ版エディターの Web の画面のパネルで採用、機能を絞る）

- 何か: 文字列から QR コードの升目(暗い升目と明るい升目の並び)を作る Rust のライブラリ。誤り訂正の水準と版は文字列の長さから選び、文字列を数字・英数字・バイトの部分に分けて符号化する。**default-features を無効化する**と、画像の出力(`image`)と SVG の出力(`svg`)の機能が外れ、依存の木に増えるのは整数の安全な変換の `checked_int_cast` だけである
- メリット: 升目の生成だけを使い、描画は SengenEgui の二次元の描画の欄へ黒い四角を並べて行うため、画像の資源とデコードの依存を持たない。スマホで URL を打たずに開ける(設計正本の判断5)
- デメリット: 版と符号化の最適な分け方の選択は、このライブラリの実装に任せる。生成した升目の読み取りやすさは、描く側が白い縁と升目の大きさで保つ
- 採用理由: QR コードは、符号化の規格(ISO/IEC 18004)の誤り訂正符号(リード・ソロモン)・マスクの選択・書式情報の BCH 符号を含み、自作は規格の経験的知識の再発見になる(判断基準5の(b))。使う口は文字列から升目を作る1つだけである
- 再構築判定: (b) 規格の端例(版ごとの配置・マスクの評価)という経験的知識の蓄積。数百行では再現できるが、読み取り機との互換を確かめる費用が採用より高い
- 差し替えコスト: 低。使うのは層4のエディター基盤の画面のクレート(blitz_editor_view)の `QRのマス目` の1か所だけで、他の層は qrcode を知らない
- 制約: 依存の白リストは層4のエディター基盤の画面のクレート(blitz_editor_view)だけに許す。既定機能を使わない(ワークスペースの依存の機能台帳が強制する)

### ron — 物語帳の保存の形の読み書き（物語編集の道具のコアで採用、版を移植元にそろえる）

- 何か: Rust のデータ構造を RON(Rusty Object Notation。構造体・列挙・並びを Rust の見た目に近い文字で書く形式)へ書き、RON から読む serde 対応のライブラリ。既定機能は無い
- メリット: 移植元(GameScriptingTheory)の物語帳(`物語帳.ron`)は RON の版2で書かれており、同じ形式のまま読み書きすれば、欄の名前・並び・列挙の書き方・整形まで移植元と同じバイトの並びになる。既存のデータを変換せずに開ける(`_doc/設計/エディターのWeb配信基盤.md`「判断3の2」)
- デメリット: 依存の木に `base64`・`bitflags`・`unicode-ident` が加わる(既に木にあるものを除く)。RON の版が変わると整形の細部(インデントや改行)が変わりうるため、移植元と同じ 0.10 に版を固定する
- 採用理由: 移植元の保存の形を変換せずに読み書きするためである。自作の RON の読み書きは、形式の端例(列挙・省略可能な欄・文字列の逃げ方)の経験的知識の再発見になる。JSON へ移すと、移植元のデータを変換する工程と変換の誤りが生まれる
- 再構築判定: (b) 形式の端例という経験的知識の蓄積。整形の細部が移植元と1バイトまで一致する必要があり、自作で再現する費用が採用より高い
- 差し替えコスト: 低。使うのは `blitz_story_editing_core` の保存の形(`保存の形def/` の素データの読み書き)の1か所だけで、他のクレートは ron を知らない
- 制約: `blitz_story_editing_core` だけが依存する。通信の形には使わない(道具の通信の変換は JSON を使い、ron を知らない)。版は移植元の `GameScriptingTheory` の `ron` と同じ 0.10 にそろえる

### crc32fast — 容れ物の形式の保存単位の照合値（モデル編集の道具のテクスチャと材質で採用）

- 何か: バイト列の CRC-32(IEEE の多項式。zlib と PNG と同じ値)を計算する Rust のライブラリ。CPU の命令(SSE4.2・PCLMULQDQ など)があれば使い、無ければ表引きで計算する。既定機能(`std`)だけを使う。バージョンは 1.5 である
- メリット: モデルのファイルの容れ物の形式は、保存単位ごとに、保存単位の本体の全体から計算した照合値(チェックサム。壊れたかどうかを見つけるために、中身から計算する数)を付け、読むときに計算し直して合わない保存単位を採らない(`_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4)。自動保存のファイルの末尾が切れたときに前の保存単位まで読むためである。`png` が推移する依存としてすでに使っており、依存の木は増えない
- デメリット: CRC-32 は誤りを見つける値であり、改ざんは防がない。容れ物の形式が防ぎたいのは、書き込みの途中で止まった保存単位と、ディスクの上で壊れた保存単位であり、改ざんは対象にしない
- 採用理由: CRC-32 の表引きの計算は数十行で書けるが、数百 MB から 1 GB の桁の保存のたびに全部の保存単位を計算するので、CPU の命令を使う速さが要る。公開の仕様の枯れた実装であり、判断基準1の「枯れた公開仕様の実装」に当たる
- 再構築判定: (a) 導出可能な規則。再構築はできるが、CPU の命令を使う実装を自作する経済性が無い
- 差し替えコスト: 低。使うのは `blitz_editor_core` の先頭データと塊の列の書き方と読み方(`先頭データと塊の列def/保存単位の本体def.rs`・`先頭データと塊の列def/保存単位の本体の読み手def.rs`)の2か所だけで、他のクレートは crc32fast を知らない
- 制約: 直接依存してよいのは blitz_editor_core だけである(依存の白リストが強制する)。`png` が推移して使うことは禁じない

### trash — OS のごみ箱へ送る（エクスプローラーのファイルの操作で採用、機能を絞る）

- 何か: ファイルとフォルダーを OS のごみ箱へ送る Rust のライブラリ。Windows では IFileOperation、macOS では Finder、Linux では freedesktop のごみ箱の仕様で送る。版は 5.2 で、既定機能のうち Windows の COM の初め方(`coinit_apartmentthreaded`)だけを使い、Linux でごみ箱の中を並べるときの日時の解析(`chrono`)は使わない
- メリット: エクスプローラーで消した物を、利用者が OS の普段の手順で戻せる。Unity の Project ウインドウと同じ振る舞いである。消した物をプロジェクトの作業フォルダー `.blitz/` へ置くと、フォルダーごと消してよいという作業フォルダーの決まりと食い違う
- デメリット: Windows の COM を初める。ごみ箱を持たないドライブでは失敗する。失敗したときは何も消さずに理由を知らせる
- 採用理由: OS ごとのごみ箱の仕様(Windows の COM の呼び方、freedesktop の情報ファイルの書き方)は公開の仕様の実装であり、判断基準1の「枯れた公開仕様の実装」に当たる。自作すると Windows の `unsafe` な COM の呼び出しを層3に持ち込む
- 再構築判定: (b) 経験的知識寄り。OS ごとの癖(ごみ箱の無いドライブ・長いパス)は実機で再発見するしかない
- 差し替えコスト: 低。使うのは `blitz_editor_core` のエクスプローラーの操作でごみ箱へ送る1か所だけで、他のクレートは trash を知らない
- 制約: 直接依存してよいのは blitz_editor_core だけである(依存の白リストが強制する)

### libloading — ゲームのDLLの実行時の読み込み（試遊のDLLで採用）

- 何か: 動的ライブラリ(Windows の DLL)を実行時に開き、中の関数の記号を探す Rust のライブラリ。版は `=0.8.9` に固定する
- メリット: エディターがビルドし直したゲームのDLLを、エディターを閉じずに読み込める。OS の読み込みの呼び出し(`LoadLibrary`・`GetProcAddress`)を安全な型で包む。`ash` の既定の機能 `loaded` が Vulkan の読み込みのためにすでに推移する依存として使っており、依存の木は増えない
- デメリット: 記号を探して得た関数の型は呼び出し側が保証する(`unsafe`)。読み込んだ DLL の外し方を誤ると、DLL の中を指す値が残って落ちる
- 採用理由: ゲームのDLLを実行時に読み込むためである。OS の読み込みの呼び出しを自作で包むと、記号の解決と解放の境界の事例の経験的知識の再発見になる(判断基準5の(b))
- 再構築判定: (b) OS ごとの読み込みの境界の事例という経験的知識の蓄積。自作の費用が採用より高い
- 差し替えコスト: 低。直接使うのは読み込み器のクレート(blitz_game_dll_loader)の `unsafe` を書く1つのモジュールだけで、他のクレートは libloading を知らない
- 制約: 直接依存してよいのは blitz_game_dll_loader だけである(依存の白リストが強制する)。`ash` が推移して使うことは禁じない

### syn + quote + proc-macro2 — 手続きマクロの字句の読み書き（パーツとゲームの物の木の第10段階で採用）

- 何か: Rust の手続きマクロ(コンパイラがコードの字句を渡し、返した字句をコードとして組むマクロ)を書くための3つのライブラリ。syn は字句を struct・enum・属性・型の構文の木へ読み、quote は構文の木と字句から返す字句を組み、proc-macro2 は2つが共に使う字句の型である。どれも既定機能だけを使う。版は syn が 3.0.0、quote が 1.0.47、proc-macro2 が 1.0.107 である
- メリット: ゲームのコードが `#[derive(ゲームの物の型)]`・`#[derive(ゲームのコンポーネント)]`・`#[derive(欄の選択肢)]` を付けるだけで、不変の識別子の trait の実装と、目録へ書く宣言の実装が書ける(`_doc/設計/パーツとゲームの物の木.md` の判断11)。書き誤りは悪い字句を指すコンパイルの誤りになる。3つとも serde_derive・thiserror-impl・tokio-macros などが推移する依存としてすでに使っており、依存の木は増えない
- デメリット: 手続きマクロのクレートを変えると、derive を付けたゲームのクレートを組み直す。手続きマクロが展開した字句は、展開先で見えないので、誤りの読みにくさが展開の書き方に左右される
- 採用理由: Rust の derive は手続きマクロでしか書けず、Rust の字句を構文の木へ読む規則を自作すると、言語の構文の全部を写すことになる。syn は Rust の構文の事実上の標準の読み手であり、判断基準1の「枯れた公開仕様の実装」に当たる
- syn の版の選び方: ワークスペースのビルドは syn の 2.0.119 と 3.0.0 の両方を組んでいる(2 は thiserror-impl 1・gltf-derive・graphite-macros・ts-rs-macros が、3 は serde_derive と thiserror-impl 2 が使う)。どちらも新しく組むものは無い。3 を選んだのは、エコシステムの代表(serde と thiserror の新しい版)が 3 へ移っており、2 を使う依存が減ったときに、このリポジトリだけが 2 を残す形を避けるためである。使う API(struct と enum の読み取り・属性の `parse_nested_meta`・字句の位置の付いた誤り)は 2 と 3 で同じである
- 再構築判定: (d) エコシステムの合意に近い。Rust の手続きマクロの字句の型(proc-macro2)と読み手(syn)は、ほぼすべての derive が共有する規格であり、自作すると独自の読み手になるだけである
- 差し替えコスト: 低。直接使うのは手続きマクロのクレート(blitz_game_derive)の字句の読み取りと実装の字句の組み立てだけで、他のクレートは3つを知らない。derive が書く実装の形(目録のクレートの宣言の型を呼ぶ式)は、手続きマクロの道具を替えても変わらない
- 制約: 直接依存してよいのは blitz_game_derive だけである(依存の白リストが強制する)。ほかのクレートの derive が推移して使うことは禁じない

### cpal — OS の音の出口(声の再生の最小の通しで採用。Windows のビルドだけ)

- 何か: OS の音の出口(Windows では WASAPI)を、標本の列を書き込む関数1つで開く、Rust の音の入出力の薄い層。RustAudio が保守し、rodio・kira・Bevy の音の下で使われている。版は `0.18`
- メリット: 欲しいのは「機器を開いて、標本を書き込む関数を呼んでもらう」ことだけであり、それだけを持つ。復号・混ぜ方・周波数の変換は `blitz_audio` が自分で持つ
- デメリット: Linux では ALSA の開発用のライブラリ(libasound2-dev)をビルドに要する。推移的依存として `windows` 系のパッケージが増える
- 採用理由: rodio と kira は、その上にミキサーと復号を持ち、使わない機能と依存を増やす。WASAPI を `windows` のクレートで直に書く案は、cpal と同じことを unsafe の FFI で自分で書くだけで、得るものが無い(判断基準5の(b))
- 再構築判定: (b) OS ごとの音の出口の事例(標本の形式・機器の既定・スレッドの決まり)という経験的知識の蓄積。自作の費用が採用より高い
- 差し替えコスト: 低。cpal を名指すのは `blitz_audio_output` の中の1つのモジュールだけで、ほかの層は `音の世界` の公開の口だけを知る
- 制約: `blitz_audio_output` だけが、しかも Windows 向けのビルドでだけ依存する(`[target.'cfg(windows)'.dependencies]`)。Linux の VM でワークスペースのビルドを落とさないためである。設計は `_doc/設計/音の世界と声の再生.md`

### time — OS の地域の時差を読む(ログとランチャーの時刻を地域の時刻で見せる #562 で採用、機能を絞る)

- 何か: Rust の日付と時刻のライブラリ。版は `0.3`。既定機能を切り、機能 `local-offset`(ある瞬間に OS の地域の設定が使っていた協定世界時からの時差を返す `UtcOffset::local_offset_at`)だけを使う
- メリット: Windows では `SystemTimeToTzSpecificLocalTime` を呼び、夏時間を含む時差を、失敗を `Result` で返す形で読める。Windows で増える依存は `time`・`time-core`・`deranged`・`num-conv`・`powerfmt` の小さなクレートだけである
- デメリット: Linux では、複数のスレッドが動いているプロセスでは時差を答えない(健全性のための制限)。そのときは時差0の協定世界時で書く(表記に `+00:00` が付く)
- 採用理由: OS の地域の設定を読むには OS の API を呼ぶ unsafe が要り、unsafe を書いてよいのは `blitz_render` などに限られる(`.claude/規約/コード/型と誤り.md` の「unsafe の規律」)。`chrono` の地域の時計は、Windows で OS が答えられないときに panic する(`Local::offset_from_utc_datetime` が内部で unwrap する)ので、panic のフックの中でも時刻を書くログには使えない。暦の変換と書式は `blitz_log` の `暦の日時` が持ち続け、このクレートには時差を読むことだけを任せる
- 再構築判定: (b) OS ごとの地域の設定の読み方という経験的知識の薄い層。自作は unsafe の FFI を書くことになり、規約の外である
- 差し替えコスト: 低。`time` を名指すのは `crates/blitz_log/src/協定世界時からの時差def.rs` の `from_osの地域の設定` の1か所だけで、ほかは `協定世界時からの時差` の型だけを知る
- 制約: `blitz_log` だけが依存する

## 候補ライブラリ（未採用。採用時に上記方針の審査を通す）

以下は計画上の候補であり、**まだ採用していない**。各節目の着手時に説明責任テストを通し、本節へ移してから使う。

- cosmic-text（文字組版）: **(b)寄りに注意**。OpenType/Unicode仕様の実装だが、実フォントの癖・多言語の端例という経験的知識の塊（シェーピング部は HarfBuzz 約20年分の移植）。winit 同様「置き換えにくい側」と認識した上で審査する
- taffy（UIレイアウト）: (a) CSSレイアウト仕様の実装。うちはブラウザ互換が不要（自分のUIだけレイアウトできればよい）ため、自作との比較審査が成立する
- rapier（剛体物理）: (a) だが規模が大きく、剛体はエンジンの存在意義の外のため再構築の経済性なし。エンジンの語彙で包んで境界に隔離する
- kira（オーディオ）: (a/b) ミキシング数学 + OS音声層の経験的知識。採用審査時に評価
- Slang はライブラリではなくシェーダーコンパイラ（Khronos 管轄のツールチェーン）。ビルド時にコンパイラとして呼び出す外部ツールの扱いで、リンクされずランタイムに入らない

## ビルドとツール

```
cargo build             # 全クレート（blitz_shader_spirv の build.rs が shaders/ を slangc で SPIR-V へコンパイル）
cargo xtask compile-assets  # glTF・画像・高さ格子からtarget/runtime_assets（板の世界）とtarget/terrain_assets（地形世界）へ実行時形式を生成
cargo xtask watch-assets    # ソース依存を監視し、変更時に実行時アセットを再生成
cargo xtask bake-project --project <プロジェクトフォルダー> --world <世界のファイル> --out <出力>  # プロジェクトの世界のファイルと人物のフォルダーを、GUI 無しで <出力>/実行時アセット へベイクする(使い方は _doc/設計/人物定義の書き方.md の6節)
cargo xtask building-prefabs --project <プロジェクトフォルダー> [--上書き]  # 置ける建物と動物の見た目のプレハブを、ゲームと同じ組み立て規則で部品のモデルから組み、<プロジェクトフォルダー>/素材/組んだ建物と動物 へ書く(既にあるアセットの識別子のファイルは飛ばして報告する。使い方は _doc/設計/ネイティブ版エディターの使い方.md の「見た目のプレハブ」)
cargo xtask check-people --project <フォルダー> [--json]  # 人物のフォルダーと進行の定義を検査し、問題と警告を全部並べる(使い方は _doc/設計/人物定義の書き方.md の6節)
cargo xtask judge-scenes --project <フォルダー> --chapter <章> --time <時間帯> [--person <ID>] [--json]  # 章と時間帯で、人物ごとに当たる場面と話しかけられるかと、1回目と2回目に出る会話と警告を出す(同じ6節)
cargo xtask judge-scenes-in-game --asset-root <出力>/実行時アセット --chapter <章> --time <時間帯> [--json]  # ベイクした台本とゲームの町の会話で、人物ごとに当たる場面と1回目・2回目に出る会話を出す(judge-scenes と同じ欄。同じ6節)
cargo xtask list-dialogue --project <フォルダー> [--person <ID>] [--json]  # 台詞と台詞の識別子の一覧を出す(同じ6節)
cargo xtask scene-table --project <フォルダー> [--person <ID>] [--json]  # 人物ごとに、章と時間帯の全部の組の判定と場面の表と警告を出す(同じ6節)
cargo run -p blitz_app  # 実行(本番のゲームの実行ファイル。--scene <id> / --particles / --report-gpu-times 等はcli.rs参照）
cargo run -p blitz_app_dev  # 開発用の実行ファイル(本番と同じ起動引数で起動し、開発用の画面を起動の時点から出して F3 で隠す)
cargo run -p blitz_app_dev -- --input-script <台本のファイル> <本番と同じ起動引数>  # 台本に書いたキーの操作を、描画機会ごとに人のキーと同じ道でゲームへ与える(開発用の実行ファイルだけが受ける。台本は1行に「描画機会の番号 操作 キー」を空白で区切って書き、番号は起動の最初の描画機会を0と数える。操作は 押す・離す・押して離す。キーは Enter・Escape・Space・ArrowUp・ArrowDown・ArrowLeft・ArrowRight・ShiftLeft・F4〜F8・KeyW・KeyA・KeyS・KeyD・KeyQ・KeyE。空の行と # で始まる行は読み飛ばす。押して離すを同じ描画機会に与えて1回の押下として届くのは、押下を旗で覚えるキー(Enter・Escape・Space・F4〜F8)だけである。ArrowUp・ArrowDown・ArrowLeft・ArrowRight・ShiftLeft・KeyW・KeyA・KeyS・KeyD・KeyQ・KeyE は押している間だけを見るため、押す行と離す行の描画機会を分けて書く。--frames を付けた起動ではカメラの操作が固定姿勢になるため、KeyW・KeyA・KeyS・KeyD・KeyQ・KeyE を与えてもカメラは動かない。台本は終わりを決めないので、`--frames <数> --dump-frame <名前>` と組み合わせると、決まった数を描いて最後の絵を書き出して終わる。参照: _doc/計画/実機で確かめること.md の「AI が通すときは」)
cargo xtask             # 開発ツールの一覧表示（xtask のツールの一覧。Python と bash の道具は scripts/ にある）
cargo xtask editor      # ゲーム開発用エディター(ブラウザ)の編集サーバーとeditor_webの開発サーバーを併せて起動する(--project <ルート>で開くゲームプロジェクトを選ぶ。大域編集・チャンク編集・建物編集・マテリアル台帳の4ツール・保存・ソースアセット書き出し・ブラウザなしの適用まで実装済み)
cargo xtask bake-building <建物定義ID>  # 建物エディターが保存した格子1件を平らな1チャンクの中央へ置いた検証世界をベイクし、歩行の器で開く(--bake-onlyでベイクまでで止める)
cargo xtask contract-export # editor_serverのRust側の型からeditor_web/src/生成配下のTypeScript契約ファイルを生成し直し、型を生成するクレートの型から editor_browser/src/生成配下のファイルを生成し直す
cargo xtask browser-contract-export # 型を生成するクレートの型から editor_browser/src/生成配下のTypeScriptのファイルだけを生成し直す(コミットしない生成物。コード健康診断の標準列とブラウザ側のビルドの前に走る)
cargo xtask installer   # ネイティブ版エディター(crates/blitz_editor。仮の名前)をreleaseでビルドし、cargo-aboutで第三者のライセンス表示を作り、Inno Setup 6でsetup.exeを<出力の木>/editor_installer/へ組み立てる(定義はinstaller/blitz_editor.iss、ライセンス表示の設定はinstaller/notices/。クレート・ISCC.exe・cargo-aboutのどれかが無ければ何が足りないかを出して止まる。参照: _doc/設計/ネイティブ版エディター基盤.md の判断9)
cargo xtask playtest-build  # 試遊のための開発中のビルド。エディター(feature `試遊`)・開発用のエディターの実行ファイル(`blitz_editor_dev`。feature `試遊`)・エンジンの共有DLL・ゲームのDLLを、`--target <ホストのターゲット名>`(`x86_64-pc-windows-msvc` のような、CPU・OS・ABI を並べたターゲットの名前)と `-C prefer-dynamic -C panic=unwind` を付けた1回の cargo の起動で組む。組んだ後に、取り込みの表(実行ファイルが読み込む DLL の名前の一覧。PE のインポートテーブル)を確かめる。次に、`target` の下の開発中のビルドフォルダーへ成果物を並べ、ビルドの記録を最後に書き、共有DLLの公開名の数を出す。フォルダーの2つのエディターは、どちらも再生できる(読み込み器は、動いている実行ファイルの名前で、記録のどちらの役割と照らし合わせるかを選ぶ)。`RUSTFLAGS` の類が残っていれば、コマンドは断る。`CARGO_TARGET_DIR` は、出力先を既定の出力の木から動かすときだけ断る(参照: _doc/設計/試遊.md の判断13)
cargo xtask ui-catalog   # UIのカタログ(エディターとは別の開発の実行ファイル。クレート `blitz_editor_ui_catalog`)をデバッグ版で組んで起こす。SengenEgui の部品の種類(行)と状態(列)を表に並べ、エディターのデザイン(標準とミュシャ風)を上の切り替えで1つずつ見せる。GPU とウインドウを使い、ウインドウを閉じるまで待つ。エディターの実行ファイルは組まず、インストーラーにも入れない(参照: _doc/設計/UIのカタログの実装の設計.md)
cargo xtask editor-smoke  # エディターの開発用の実行ファイル(`crates/blitz_editor_dev`)をデバッグ版で起こし(`--screen-check <通しの自動テストフォルダー> [描く回数]`。フォルダーはコード健康診断の出力ルートの下の `editor_smoke` を走らせる前に空にして渡し、走らせた後も残す。描く回数は開発用の実行ファイルの既定の1200)、決まった回数だけ描いて、シーンビューの矩形の中の3Dの絵・矩形の外の上のツールバー・下の棚・右のインスペクターのUI・検証層の指摘0件・自動露出がカメラを倒してから収束を待つ時間(10秒)のうちに落ち着いたこと・見下ろし図を出したメインでないウインドウの寸法を変えるあいだ GPU の全作業の完了を待った回数が0回であること・3Dの絵に関係しない操作と1つのシーンビューの視点だけを動かす操作でほかのシーンビューの3Dを描き直さないこと・二つ目のシーンビューを置いたメインでないウインドウの寸法を変えるあいだ待った回数が0回でそのシーンビューが3Dを描き直し、閉じる要求でそのウインドウと二つ目のシーンビューが閉じることを開発用の実行ファイルに判定させ(決まった回数を描き終える前にウインドウが閉じられたときは、何も判定していないため失敗にする)、合否を終了コードで返す(自動露出の一次計測の行も出す。GPUを使うため、ほかのGPUの実行と重ねない。参照: _doc/設計/ネイティブ版エディター基盤.md の段階Dの手順(9))
cargo xtask editor-four-views-gpu-time  # エディターの開発用の実行ファイル(`crates/blitz_editor_dev`)をリリース版で起こし、`cargo run --release -p blitz_editor_dev -- --four-views-gpu-time <出力先>` と同じ起動で、シーンビュー4つの GPU 時間を計測する
<開発中のビルドフォルダー>/blitz_editor_dev.exe --play-script <プロジェクトのフォルダー> <世界のファイル> <台本のファイル>  # エディターの開発用の実行ファイルで、プロジェクトを使い始めて世界のファイルを開き、台本に書いた操作を、最初の描画を終えた時刻からの経過秒ごとに行い、終える行でウインドウを閉じる(世界のファイルは、プロジェクトのフォルダーの下に置く。プロジェクトのフォルダーの外の世界のファイルは開けず、お知らせ欄に理由が出る。再生は `cargo xtask playtest-build` が並べたフォルダーの実行ファイルでだけ動く。台本の書き方: 1行に「経過秒 操作 引数」を空白で区切って書く。経過秒は、エディターが世界のファイルを開いて最初の描画を終えた時刻から数えた0以上の秒数であり、小数を書ける(再生を始めた時刻からではない)。操作は 再生の選択肢を選ぶ <番号>・再生を切り替える・押す <キーかボタン>・離す <キーかボタン>・押して離す <キーかボタン>・ゲームビューを指す <横の百分率> <縦の百分率>・ゲームビューの絵を書き出す <PNG のファイル>・コピーする <元のファイル> <先のファイル>・消す <ファイル>・終える のどれか。番号は、再生の選択肢のメニューの上から0番目として数え、起動したときに標準出力へ出す一覧で確認できる。メニューに無い番号の行は失敗に数える。再生の選択肢を選ぶは再生していないときだけ効き、再生中の行は失敗に数えるので、先に再生を切り替えて止める。キーは Enter・Escape・Space・ArrowUp・ArrowDown・ArrowLeft・ArrowRight・ShiftLeft・F4〜F8・KeyW・KeyA・KeyS・KeyD・KeyQ・KeyE のどれかで、--input-script と同じ名前である。ボタンは 左ボタン・右ボタン・真ん中ボタン のどれか。キーとボタンは、人が押したのと同じく再生中のゲームビューへの入力として渡し、再生していないときのキーとボタンの行と、ゲームが入力を受け取っていないとき(再生を始めてからゲームビューの上でまだボタンを押していないとき)のキーの行は失敗に数える。押して離すは同じ描画で押して離すので、ゲームが押し下げたことを覚えるキー(Enter・Escape・Space・F4〜F8)とボタンにだけ書ける。ゲームが押している間だけ読むキー(ArrowUp・ArrowDown・ArrowLeft・ArrowRight・ShiftLeft・KeyW・KeyA・KeyS・KeyD・KeyQ・KeyE)は、押す と 離す を別の行に分け、間に時間を空ける(押して離すに書くと、台本を読んだ時点で失敗にする)。ゲームが入力を受け取り始めるのは、人と同じく、ゲームビューの上でボタンを押したときであるため、キーの前に ゲームビューを指す と 押して離す 左ボタン の行を書く。ゲームビューを指すは、メインのウインドウに置いたゲームビューの欄の左上を0、右端と下端を100とした0以上100以下の整数の位置へカーソルを動かす(再生を始めてゲームビューを1回描いた後に書く)。ゲームビューの絵を書き出すは、次の再生中の描画で読み戻したゲームビューの欄(重ねた板と UI を含む)を PNG で書き、書き出し先のフォルダーはあらかじめ用意しておくこと。再生していないときの「ゲームビューを指す」・「ゲームビューの絵を書き出す」の行と、書けなかった行は失敗に数える。ファイルのパスは空白を含められず、相対パスは起動した作業フォルダーから読む。「コピーする」はコピー先のファイルを一時ファイル経由で書き換え、人がテキストエディターで保存したのと同じにする。「終える」はいちばん後の経過秒に1行だけ書く。待つ操作は無いので、前の行の結果(人物の再ベイクなど)がログに出るまで待てるよう、次の行の経過秒を十分に空ける。同じ描画に当たった行は書いた順に実行するが、「コピーする」・「消す」はその場で実行し、「再生の選択肢を選ぶ」・「再生を切り替える」・「押す」・「離す」・「押して離す」・「ゲームビューを指す」はエディターが次の描画で実行し、「ゲームビューの絵を書き出す」は次の描画の絵を書く。そのため、回した入力の行より、後の秒に書いた「コピーする」・「消す」が先に効くことがある。同じ描画に当たった入力の行(「再生の選択肢を選ぶ」・「再生を切り替える」・「押す」・「離す」・「押して離す」・「ゲームビューを指す」)は、1つずつ次の描画へ回し、「終える」は回した行を全部実行してから実行する。空の行と # で始まる行は読み飛ばす。`--input-script` の1列目は描画機会の番号だが、この台本の1列目は秒である。起動したときに再生の選択肢のメニューの番号と名前の一覧を標準出力へ出し、実行した行と、台本が選んだ選択肢の名前も標準出力へ出す。終えたときに、実行した行の数と、実行に失敗した行(ファイルの操作の失敗と、メニューに無い番号か再生中の再生の選択肢を選ぶ行と、再生していないときのキー・ボタン・ゲームビューを指す行・絵を書き出す行と、ゲームが入力を受け取っていないときのキーの行と、書けなかった絵の行)の理由と、検証層の指摘の件数を出して、失敗した行が無く指摘が0件なら成功の終了コードを返す。この合格は、台本が終える行まで走ったことだけを表し、人物を再ベイクしたか・再生できないお知らせが出たか・キーでゲームが何をしたかは表さないので、エディターのログと書き出した絵を読んで見る。参照: _doc/計画/実機で確かめること.md の「AI が通すときは」)
cargo xtask verify      # コード健康診断の標準列 (conform -> design-verify -> graphite-check -> supply-source-assets -> fmt --check -> check -> clippy(feature `blitz_editor/試遊` と `blitz_game_rules_dll/editor` と `blitz_game_catalog_export/editor` と、型を生成する4つの `typescript` つき) -D warnings -A dead_code -> test)。--before-merge を付けると、マージの前の最後のコード健康診断として conform の次に scaffold-check が入り、clippy が dead_code も数える。既定では全部の段を、落ちた段があっても最後まで走らせて、落ちた段を最後に一覧で出す(1つでも落ちれば終了コードは0以外)。頼っている段が落ちた段は飛ばす(browser-type-check と browser-lint は browser-supply に、clippy は check に、test は check と supply-source-assets に頼る)。`--fail-fast` を付けたときだけ最初に落ちた段で止める(使い分けと理由は `xtask/src/verify/sequence.rs` の冒頭にある)。全段の出力を1文字も落とさず<出力の木>/verify-logs/<ブランチ>_<先端の短いハッシュ>_<時刻>.logへ書き、その絶対パスを端末の最初と最後に表示する。ログが一次の記録であり端末はその複製先であるため、端末へ書けなくなっても流れは最後までログへ残る(その場合は段が全部通っていてもコード健康診断を失敗にする)
cargo xtask scaffold-check  # 回帰テストフォルダー(クレートの src/テストツール/)の外に残ったテストの関数を列挙し、1つでもあれば失敗する。名前の末尾が 足場tests のファイルの分は消し忘れとして分けて示す(参照: `.claude/規約/テストの方針.md` の「テストの方針」)
cargo xtask conform     # 規約適合の機械検査（行数・禁止文字列・依存白リスト・参照パス実在・文書内の節参照実在・vulkan配下のDrop実装禁止）
cargo xtask conform-docs  # 文書だけを直したときに効く検査（_doc/ と README.md の節参照の実在）だけを走らせる。ソースを直したときは conform を走らせる
cargo xtask type-metrics  # 型ごとの宣言の件数（構造体はフィールド数、列挙は枝数）・impl分散ファイル数・メソッド数を多い順に表示（違反判定はしない計測専用）
cargo xtask smoke       # DoD自動検証: 17ステージの自己操作つき実行 + validation件数 + ピクセル読み戻し判定。標準サンプル(ヘルメットとキツネ。`cargo xtask fetch-assets` で取る)を取得していないときは、ステージを飛ばして成功にせず、走らせる前に未取得の名前を挙げて失敗にする
cargo xtask clean-build-cache [--dry-run]  # 差分ビルドの中間データ・codexレビュー用のビルドの出力先・作業ツリーごとのビルドの出力先を、実在するものだけ消して解放した容量を1行ずつ表示（--dry-runで消さずに一覧だけ出す。いま使っている出力先は消さない。消して失うのは次の1回のビルドが差分でなくなることだけ）
cargo xtask bench       # リリース版固定シーンのベンチマーク（GPU時間 + CPU側フレーム間隔 + GPUメモリ確保統計）
cargo xtask bench-display-timing  # benchに実表示間隔の計測を追加（計測が描画ループを止めるためbenchの時系列とは比較不可）
cargo xtask streaming-bench [フレーム数]  # 固定経路のチャンク読込: 予算を十分に取った反復のRAM・VRAM推移（人が読む）と、縮退させた読込・解除順の再現（2回の実行のそれぞれで縮退が起きたことも判定する）
cargo xtask origin-invariance # 世界全体へkm級の大域平行移動を加えても読み戻し画像がバイト一致し、カメラの微小移動には応答することを確認する
cargo xtask lod-crack   # 地形LODの段差0・1・最大を四方向・細粗入替・片側欠落で描き、判定領域に背景色が露出しないことを確認する
cargo xtask sky-draw    # 地形世界を空ありと空なしで描き、空が塗った画素・天頂と地平の色の違い・ジオメトリ画素のバイト一致・空パスのGPU時間を判定して絵をPNGへ書き出す
cargo xtask sky-time    # 空を持つ地形世界を4時刻で描き、同一時刻のバイト一致・隣り合う時刻の空色と明部と暗部が変わること・夜明けと夕方の空平均色のバイト一致・夜に3成分すべて0の画素が無いことと夜の明部p95がほかの3時刻より小さいこと・太陽円盤の高輝度画素数の許容範囲と円盤の明るさだけを変えた対の不変・代表画素のCPU正本との一致を判定して絵をPNGへ書き出す
cargo xtask distant-environment # 遠方環境の立方体画像をvalidation層を有効にしたウインドウ無しのGPUで焼いて読み戻し、遠方環境キーの判定・validationの指摘0件・太陽円盤放射輝度だけを変えた対のバイト一致・全テクセルの有限性と非負・代表テクセルのCPU正本との一致・面境界の連続性を判定する
cargo xtask derived-environment # 与えた遠方環境の上に拡散照度・鏡面畳込み・反射率積分表をvalidation層を有効にしたウインドウ無しのGPUで焼いて読み戻し、定数環境での解析解との一致・全テクセルの有限性と非負・粗さを上げたときのばらつきの単調な減り・最詳細段が遠方環境の複製であること・面境界の連続性・代表テクセルのCPU正本との一致を判定する
cargo xtask indirect-probe      # 金属と誘電体の板を粗さの水準ごとに並べた専用世界を本番のシーン描画経路で描き、注入した解析入力から組んだ期待値と読み戻した画素の一致を、拡散だけ・鏡面の段別・鏡面の面別(2つの時刻)・縦結合(定数の遠方環境を生成側に焼かせる)の5条件で判定し、注入なしの昼の描画で飽和と黒潰れの割合を測り、6条件ともvalidationの指摘0件を確かめる
cargo xtask local-visibility    # 平面・段差・球・凹面の合成深度をCPU正本から焼いてGPUの深度画像へ注入し、本番のフレーム経路で走った局所可視度を読み戻して正本と量子化して突き合わせ、誤差の許容(最大絶対誤差4符号値・第95百分位1符号値)・静止2フレームのバイト一致・形ごとの性質(遮蔽の有無・底から縁への薄まり・面の上の連続性)を判定する。続けて局所可視度を0と中間と1へ固定した3枚を間接照明の検収世界で撮り、動く画素と明るいまま不変の画素が両方あること・局所可視度を上げて暗くなる成分が1つも無いこと・中間の値が両端の内分に乗ることを確かめる（全条件でvalidationの指摘0件。形ごとの性質の閾値はCPU正本の性質検査の値を符号値へ写したもので、誤差の許容だけは実測へ余白を足して置く。フレームダンプとは併用できない）
cargo xtask motion-vector    # 目視見本の庭をカメラを止めた実行とカメラを1フレームおきに奥へ動かす実行の2回描き、読み戻した動きベクトル画像で、止めた実行は1画素ぶんの正規化装置座標の幅を超える画素が1つも無いこと・動かした実行はその画素が現れること・どちらも非数と無限大の画素が無いこと・両実行でvalidationの指摘0件を確かめる（段3aの確認入口であり、解析導出との許容付きの比較は段3bが持つ）
cargo xtask instance-draw # 植生インスタンス群を実機描画し、4個体が画面の4分割へ離れて描かれること・各パスの発行が1回以下であること・個体数を増やしてもGPU確保数が増えないことを確認する
cargo xtask instance-cull # 可視判定のオンとオフで植生シーンを描き、画面内の絵がバイト一致すること・視錐台外の個体が描かれなくなること・画面外の個体が落とす影が残ることを確認する
cargo xtask instance-lod  # 段を2つ持つ原型の植生シーンを描き、同じ群で2段が同時に立つこと・段の違いが遠景の画素に出ること・ヒステリシス範囲の内側の往復で段が振動しないことを確認する
cargo xtask surface-layer-draw # 地表材質の4層で塗った専用のエディター世界を本番のストリーミング経路で実機描画し、層ごとのタイルの純色が四隅に出ること・北を向いた絵と南を向いた絵で四隅の層が180度入れ替わること・チャンクの境目をまたいで一様に塗った世界で混ざり物が出ないことを確認する
cargo xtask material-reload-draw # 同じ形を2材質で塗るシーンを1つのプロセスで走らせ、材質の係数だけが違う生成物へ実行時アセットを差し替えた前後の絵を読み戻し、差し替え前が旧世代の色・差し替え後が新世代の色であること・どちらの絵にも相手の世代の色を持つ画素が1つも無いことを確認する
cargo xtask shader-reload-draw # 遠方環境の契約を選ぶ世界を1つのプロセスで走らせ、複製した検収用シェーダーディレクトリの定数近似側だけを書き換えて、差し替え成功の行がちょうど1回出ること・validationの指摘0件・差し替えの前後の読み戻し画像がバイト一致することを確認する
cargo xtask prop-multi-material-draw # Blenderが生成した材質3つの小物を実機描画し、材質の数だけ色の山が立って互いに別の色であること・上位の色が物体をほぼ覆うこと・シーンパスの発行数が材質の数と一致することを確認する
cargo xtask instance-stream # 地形と植生が同居する25チャンク世界を本番のストリーミング経路で走らせ、束の追加と解除で植生の状態が生まれて消えること・解除の後に残留がないこと・可視判定の変動がディスクI/OもGPU確保も動かさないことを確認する
cargo xtask terrain-visual # 金属度と粗さの水準ごとに並べた球とBlender生成の小物を置いた庭を、一日の代表4時刻で実機描画し、validationの指摘0件だけを確かめて目視用のPNGを4枚書き出す（画素の基準値は持たない）
cargo xtask ibl-step # 遠方環境の更新を間引く区間の境目を通過する瞬間を一日ぶん全部（現在の刻みで上りと下りの326件）走査し、通過した時刻へカメラ・太陽方向・直接光・空背景を固定したまま、間接照明を焼く太陽天頂区間だけを下側と上側へ差し替えた対の圧縮前HDRを撮って、目視見本の固定領域（地面の拡散と粗さ水準別の球8つ）ごとに明るさと色の段差（最大・p95とそれが出た境目通過）を報告する。地面の段差が最大の境目通過では下側・上側・下側の3枚を撮ってA/B/A対照を判定し、順位で選んだ代表4点の対をトーンマップ後のPNGで書き出す（刻みの最終値と上限を制定するための実測。段差の大きさの判定値は持たず、機械判定はvalidation 0件・全値の有限性・A/B/A対照の3つ。生値はtarget/ibl_step/raw.tsv）
cargo xtask auto-exposure # 目視見本の庭を正午で3回実機描画し(うち1回は積和融合の有無でビンが変わる探り色を背景へ流す)、圧縮前のHDRから求めたCPU正本のヒストグラムがGPUの写しと全ビン一致すること・導出の整数の中間値がバイト一致すること・目標補正段が一致すること・2実行で追従中の補正段が一致すること・探り色が融合しない計算どおりのビンへ入ること・導出できなかったフレームが0回であること・validationの指摘0件を確認する
cargo xtask cloth-shadow-order # 異なる配置変換を持つ描画対象を2つ並べたシーンを布ありで描き、束の中の走査順を入れ替えても布の影が覆う画素が変わらないことを確認する
cargo xtask cloth-xpbd-reference # 床にも自己衝突にも触れない高さから吊るした布を硬い拘束と有限のコンプライアンスの2条件で12刻み進め、読み戻した粒子の位置とラグランジュ乗数をCPUの参照計算(正典式)と突き合わせ、あわせて直近60フレームぶんの標本が布のパスに満ちていることと、布の1刻みのGPU時間がシミュレーションの枠3.0msに収まることを確認する(Issue #36)
cargo xtask ow4-bench [チャンクあたり個体数...] [--production-draw] [--time-of-day <秒>] # 植生の密度だけを変えた25チャンク世界を各3回走らせ、CPU区間・GPU時間・計数・会計・プロセス実測と4予算の判定を採る物量計測入口（既定は400・4000・40000体、ライティングとポスト処理と空を止めた従来条件。--production-drawで本番の描画、--time-of-dayで時刻を選ぶ）
cargo xtask gen-game-map --seed <32ビットの非負整数> # クソゲー1本目のマップを乱数の種から作る。ソースアセットの生成から実行時形式へ焼くまでを1つの入口で行い、使った種をassets/fox_tour_world/map_seed.txtへ残す
cargo xtask play-fox-tour # クソゲー1本目「キツネの場所巡り」を遊ぶ。起動の前に、これから遊ぶマップがどの乱数の種の生成物かを出す（Enterではじめる・矢印キーで歩く・Escで終了確認）
cargo xtask gen-source-assets # 検証用ソースアセット（スモーク用quad・影検証シーン・板の世界25チャンク・地形世界25チャンクの高さ格子・植生世界の原型）の再生成
cargo xtask supply-source-assets # glTFが指す共有バッファ（.bin）はGitの追跡に入っていない生成物であり、欠けていれば生成器を起こしてassets/へ揃える（揃っていれば何もしない）
cargo xtask fetch-assets     # DamagedHelmet等の標準サンプル取得(smoke と render-digest の前提。取得していない機械では、smoke が走らせる前に失敗し、smoke を子に持つ render-digest も失敗する)
```

リポジトリ内ツールはすべて `xtask` クレートにコマンドとして登録されている（`参照: `.claude/規約/ツールとドキュメントの配置.md` の「ツールとドキュメントの配置」`）。
開発時は Vulkan validation layer（VK_LAYER_KHRONOS_validation、同期検証含む）を常時有効にする。

ビルドには Vulkan SDK（`VULKAN_SDK` 環境変数、slangc 同梱）が必要。
アプリは`target/runtime_assets`の版付きカタログと実行時形式だけを読む。`cargo xtask watch-assets`はカタログに記録されたソース依存を監視し、変更時に同じ安定IDの生成物を再コンパイルする。実行中のアプリは生成物のmtimeを監視し、更新を検知するとシーンを差し替える。

シェーダーは `shaders/` に Slang で書き、実行中に保存するとホットリロード（mtimeポーリング → slangc 再コンパイル → パイプライン再生成）で即反映される。

### scripts の道具

- `scripts/パネルの場面を撮る.py` — 「モデル編集」のパネルと、木の一覧のパネルとゲームオブジェクトのインスペクターを、正準の一仕事(層を足して形を作るところから、箱から天板と脚を作って机を組むところまで)のとおりに進め、71の場面ごとにウインドウ全体とパネルの切り出しの PNG を書き出す。エディターを読み上げ対応(AccessKit)つきで起こし(`--project <フォルダー> --読み上げ対応`)、Windows の UI Automation から部品の名前で押す所を探して、OS のマウスとキーで押す。名前の無い部品は、名前の付いた部品の矩形からの相対の位置で押す。Windows 専用で、クライアント領域を 1536×960 に揃える。APPDATA と LOCALAPPDATA をエディターのプロセスにだけ書き出し先の下へ向けるので、利用者ごとのエディターの設定とログに触れない。走らせる間はマウスとキーボードに触れない。走らせ方: `python scripts/パネルの場面を撮る.py <エディターの実行ファイル> <書き出し先のフォルダー>`。`--場面まで <場面の名前>` でその場面まで撮り、`--命令を受ける` を足すと閉じずに1操作ずつの命令を受ける(命令の形はスクリプトの先頭の説明文)
- `scripts/画面の色の比を測る.py` — 撮った画面の画像の、指定した矩形(か、矩形と基準の一覧の JSON)ごとに、文字の色と下地の色を分けて WCAG 2 のコントラスト比を測り、基準(通常の文字 4.5・大きい文字と部品と押せない文字 3.0。GlobalAI の issue #134 の物差し)に届くかを表で出す(`--json出力` で丸めない値の JSON も書く)。2つの領域の最も多い色どうしの比(選んだ行の下地と一覧の下地など)も測る。`答え合わせ` は、比の分かった色の組で描いた日本語の文字を測り、色の分け方を確かめる。Pillow を使う。走らせ方: `python scripts/画面の色の比を測る.py 測る <画像> --矩形 <x,y,幅,高さ>`・`python scripts/画面の色の比を測る.py 測る <画像> --一覧 <一覧.json>`・`python scripts/画面の色の比を測る.py 答え合わせ`
- `scripts/声を作る.py` — プロジェクトフォルダーの人物の台詞の行ごとに、ONE.O.NET(ポート 7601)の `/api/voice-exports` で声の WAV を作って `声/<台詞の識別子>.wav` に置き、声の過不足の一覧(声の無い台詞・声の指定が無い話者・台詞の一覧に無い声など。項目の全部は `_doc/設計/人物定義の書き方.md` の9節)を出す。話者ごとの声は `<プロジェクトフォルダー>/声の指定の表.json` に書く。`--list` は ONE.O.NET に触らずファイルも変えずに声の過不足の一覧だけを出す。中で `cargo xtask list-dialogue` を呼ぶので、リポジトリのルートで走らせる(使い方は `_doc/設計/人物定義の書き方.md` の9節)。走らせ方: `python scripts/声を作る.py --project <プロジェクトフォルダー> [--list]`
- `scripts/裁定待ちの語をCSVにする.py` — `_doc/計画/ユビキタス言語/*/裁定待ちの語/` の下の Markdown の表(表が無いファイルは `- 語: …` の箇条書き)から語の行だけを取り出し、同じ名前の CSV に書いて元の `.md` を消す。表の外の文は捨てる。読めない行が1つでもあれば、何も変えずに終了コード 1 で止まる。走らせ方: `python scripts/裁定待ちの語をCSVにする.py [--書く]`(付けなければ数えるだけ)
- `scripts/合成できる語を見つける.py` — 裁定待ちの語の CSV と確定した語から、ドメイン用語でない見込みが高い語(D判定: 識別子の注記・Rust のパス・操作の言葉の接頭語・役割の言葉の接尾語・ほかの登録された語とつなぎの語だけで組み立てられる語)を見つけ、名前ごとに判定と理由を CSV で出す。消すかは決めない。走らせ方: `python scripts/合成できる語を見つける.py [--出力 <CSV のパス>]`
- `scripts/D判定の名前を消す.py` — `scripts/合成できる語を見つける.py --出力` が書いた判定の CSV の `D` の名前を、裁定待ちの語の CSV から消す。名前が残らない行と、行が残らないファイルも消す。消すかは判断せず、判定の CSV のとおりに消す。走らせ方: `python scripts/D判定の名前を消す.py <判定の CSV>`

## アセットの保管(Git LFS)とclone

このリポジトリはアセット(製品やゲームが読む素材のファイル)を、大きさにかかわらず Git LFS（Git Large File Storage。実体の代わりに参照情報をGitへ記録する仕組み）で扱い、実体は共通の保管基盤 [git-lfs-rclone-storage](https://github.com/megaDenryu/git-lfs-rclone-storage) が置く。追跡対象は `.gitattributes` が持つ（`.heightgrid` / `.f32raw` / `.png` / `.glb` / `.jpg` / `.jpeg` / `.ico` / `.svg`）。コミットに入るのは参照情報だけであり、リポジトリは保管先を知らない（`.large-assets.toml` が論理プロファイル名だけを持つ）。アセットを大きさにかかわらず LFS で追跡する決まりは GlobalAI の規約 `作業の進め方` の「アセットは、大きさにかかわらず Git LFS で管理する」にある。新しい種類のアセットを足すときは、その拡張子を `.gitattributes` に足してからコミットする。

glTFの文書が `uri` で指す共有バッファ（`.bin`）は追跡しない。あれは `cargo xtask gen-source-assets` が書き出す生成物であり、生成物をGitへ入れると、生成の結果とコミットの中身が食い違ったときにどちらが正しいかを決められなくなるためである。cloneした直後の作業ツリーには共有バッファが1件も無いが、`cargo xtask verify` と `cargo xtask smoke` と `cargo xtask compile-assets` は読む前に `supply-source-assets` の工程を通り、欠けていれば生成器を起こして揃える。

**正本は生成器のコードと生成の入力である。** 追跡している文書（`.gltf`）は「追跡された生成のスナップショット」であり、追跡するのはレビューで差分を読むためであって、正本だからではない。正本を1つに定めるのは、生成物をGitへ入れるとどちらが正しいか決められなくなるという上の理由と同じ判断による。したがって、揃える工程が生成器を起こした後に文書の中身が変わっていれば、それは正本が変わったのにスナップショットが古いままの状態であり、工程は型付きエラーで止まって、書き直された文書をコミットするよう伝える。判定はGitの状態でなく生成の前後のバイトの一致で行うため、Gitの外に置いた木でも同じ結果になる。追跡している glTF の JSON(`.gltf`)は、正本が生成器のコードにあるスナップショットなので、アセットに入らず、LFS で追跡しない。

揃える工程が見るのは共有バッファが在るかどうかではなく、**いまの生成器といまの入力に対して新しいか**である。在るかどうかだけを見ると、生成器のコードや生成規則を変えた後も古い共有バッファを読み続け、追跡に入っていないその食い違いは差分に現れない。判定には「生成の指紋」（生成器の実行ファイルの中身と場所巡りの世界の乱数の種を1つの値へ畳んだもの）を使い、最後に揃えたときの値を `assets/source_asset_fingerprint.txt`（Gitの無視の対象）へ書く。指紋の材料には、追跡している文書の中身も入る。人が手で文書を書き換えた場合、それだけで指紋が変わって生成器が起き、上の一致の検査がその食い違いを名指す。共有バッファが欠けているか、記録された指紋がいまの指紋と違うか、その台帳が無いかのいずれかで生成器を起こす。

指紋の材料である生成器の実行ファイルの中身を読むため、この工程は毎回 `cargo build --quiet -p blitz_asset_compiler --example ソースアセットの生成` を1回起こす。生成器に変更が無ければこれは数秒で終わる（cargoが組み直さない）。

**初回のcloneは通常の `git clone` では完結しない。** cloneした時点では基盤が登録されておらず、追跡対象のファイルの展開が失敗する。次の手順を使う。PCの初期設定（基盤の実行ファイルの配置とPC設定ファイル）は `C:\devs\git-lfs-rclone-storage\_doc\利用\PC初期設定.md` が持つ。

```powershell
# 実行場所: cloneしたい親ディレクトリ
$env:GIT_CLONE_PROTECTION_ACTIVE = "false"
$env:GIT_LFS_SKIP_SMUDGE = "1"
git clone git@github.com:megaDenryu/Blitzdrache0.git
Remove-Item Env:\GIT_CLONE_PROTECTION_ACTIVE, Env:\GIT_LFS_SKIP_SMUDGE

# 実行場所: cloneされたリポジトリのルート
git lfs install --local
git-lfs-rclone-storage install
git lfs pull
git-lfs-rclone-storage doctor   # 全項目が [OK] になれば導入は完了している
```

導入の日(2026-09-05)より前にコミットされたファイルは履歴の書き換えを避けるため移行しておらず、実体のままGitに入っている。導入後に追加・変更したものだけが参照情報になる。追跡の対象を後から足した拡張子(2026-12-10 の `.jpg`・`.jpeg`・`.ico`)も、履歴は書き換えず、`git add --renormalize` で今のファイルを参照情報へ入れ直した。

## ドキュメント

- [ゲーム実行基盤](_doc/設計/ゲーム実行基盤.md) — ゲーム仕様から状態・時間意味・正本所有・依存関係・実行方式を導き、ECS・通常のRust型・物理・描画・非同期処理を適材適所で組み合わせるための最上位の設計正本。ECSをエンジンの中心概念にせず、意味上の依存を保った並列化・Storageと実行器の差し替え・専用基盤への脱出・観測可能性を定める
- [Codexの規約入口](AGENTS.md) と [Codex向けハーネス](.codex/README.md) — Astraの単独作業と、明示的に選択したLuna Maxによるオーケストレーションの工程・設定・役割を管理する。共通の設計規約は既存の正本を参照する。
- [開発計画](_doc/計画/開発計画.md) — ゴール・長期フェーズ計画・節目（M0〜M11）・自律ループの運用規約と判断基準。開発の現在地と次のタスクはここから特定する
- [エンジンフェーズ1完了報告とフェーズ2計画](_doc/計画/エンジンフェーズ1完了報告とフェーズ2計画.md) — M0〜M11のDoD、能力・品質・性能・変更容易性、設計上の可逆性を総点検し、フェーズ2の依存関係と完了定義を管理する
- [ユビキタス言語](_doc/計画/ユビキタス言語/README.md) — 全ドキュメント・全コード・全会話で使う語彙。区切られたドメインごとのフォルダに、確定した語(題目ごと)と裁定待ちの語(クレートとモジュールごと)を置く。書き手は触る領域のファイルだけを読む
- [非推奨語](_doc/計画/deprecated_words.csv) — オーナーが使うなと裁定した語のうちこのリポジトリに固有のものと、そのかわりに使う語の一覧。全リポジトリ共通の語は [.claude/GlobalAI/data/deprecated_words.csv](.claude/GlobalAI/data/deprecated_words.csv) にある(2026-09-26に分けた)。書き手は作業の最初に読む。禁止の一覧ではなく気を付ける語の一覧であり、載っていない語についてもより良い語が無いかを毎回考える（2026-09-20制定）
- [評価軸](_doc/計画/評価軸.md) — エンジン評価の4系統（能力=対象ゲーム像への到達度 / 品質 / 性能=フレーム予算比・理論性能比・物量スケーリング / 変更容易性）と判断フロー
- [技術ビジョン](_doc/計画/技術ビジョン.html) — 方針「AAA級品質を極限性能で」の技術定義。初歩からの技術解説（HTML・図解付き）、野心的到達形の目録、作り直し級の接合点、縮退設計の思想、着手順の提案。ブラウザで開く
- [検査の網羅台帳](_doc/計画/検査の網羅台帳.md) — 命名と構造の検査がどこまでを検査済みかの記録。記録の無い領域は未検査として扱い、セッションの待ち時間にローラー検査を派遣する（2026-08-11制定）
- [経過観察の記録](_doc/計画/経過観察の記録.md) — 行数が100行を超えたファイルと、型の分量が閾値を超えた型のうち、規約の8つの観点で分析して問題が無いと判断したものの記録。記録した時点の数と理由を持ち、数が増えたら記録が切れて分析し直す。`cargo xtask conform` が読んで、注意して見るものとして表示する
- [単位の実績](_doc/計画/単位の実績.md) — オーケストレーションで兵士に渡した単位ごとの、作業の種類・対象・モデル・使ったトークン・検収で弾かれた回数と理由の記録。大佐が次の単位のモデルを選ぶ手がかりに使う。単位の検収を終えるたびに1行を追記する(2026-10-13制定)
- [ハーネスがうまく働かなかったことの記録](_doc/計画/ハーネスがうまく働かなかったことの記録.md) — オーナーに直されたこと・決まりがあるのに効かなかったこと・既定のやり方から外れたこととその理由を、原因の型と直した先で1行ずつ残す記録。将軍がその都度追記し、PR をマージした節目に読み返して、同じ型が重なれば既定のやり方か仕組みを直す
- [実機で確かめること](_doc/計画/実機で確かめること.md) — アプリを起動して目で見て確かめたいことの一覧。AI は確かめを行わず、ここへ足すだけにする。確かめるのはオーナーが指示したときだけ。GlobalAI のチームの決まりの節「実機での確かめは関門でない」の一覧の場所
- [仕事の候補の一覧](_doc/計画/仕事の候補の一覧.md) — レビューの指摘・提案・思いつきなど、出どころを問わず関門を通って後へ回すことにした仕事の候補の、作業をまたいでこのリポジトリに1つの一覧。「誰が止まるか」に止まる者がいる行を先に選ぶ。GlobalAI のチームの決まりの節「仕事の候補の扱い」の場所
- [ハーネスの重複の棚卸し](_doc/計画/ハーネスの重複の棚卸し.md) — `.claude/` の役の定義・規約・スキル・コマンドを GlobalAI の正本と比べ、消す・薄くする・残すのどれにしたかの表。本文は GlobalAI の正本だけに置き、GlobalAI と同じ役をこのリポジトリで使うときの事情は `.claude/リポジトリ固有の事情/` に置く。参謀長の抜けの点検の指摘ごとの扱いも載せる
- [構造是正計画](_doc/計画/構造是正計画.md) — 全クレート構造監査(2026-08-11)が確定した違反の地図と、是正先行のオーナー裁定に基づく工事の正本（着手順0の機械強制から着手順6の定点まで2026-08-14に完了し、機能開発の保留を解除済み）
- [ゲーム開発用エディター計画](_doc/計画/ゲーム開発用エディター計画.md) — ブラウザで動くオープンワールド編集の道具(大域編集ツールとチャンク編集ツール)をこのリポジトリへ立てる工事の正本。発端のモックアップ2本・体制(実装主力=agyのGemini 3.7 Flash high、クォータ切れ後はSonnet実装員/設計と検収=親)・段1から段6の段割りと進行の記録を持つ(2026-08-19開始)
- [エディターからゲームまでの統合の作戦](_doc/計画/エディターからゲームまでの統合の作戦.md) — 4つの完成済みの系(エディター・コンパイラ・エンジン・部品カタログ)を繋ぎ「編集した世界をゲームとして歩いて確かめる」閉ループを作る工事の見取り図。プレビュー=実ゲーム実行の原則・歩行の器(場所巡りの一般化)・建物エディターの思想(Natori City Builder Coreの離散配置と塗り)・質感の戦略と、段Aから段Hの依存順を定める(2026-08-21制定。**2026-08-22に段Aから段Hまで完了した**。残る未着手は道の焼き込みの検証だけである)
- [製品の価値観](_doc/計画/製品の価値観.md) — この製品で何を目指し何を大事にするかを、オーナーの原文と判断への効き方の組で書く。ほかの規約で決まらない技術の判断の拠り所
- [製品評価の観点](_doc/計画/製品評価の観点.md) — エディターの画面のデザイン・UI・UX を、場面ごとに撮った画像で製品として評価するときの観点の一覧。何を撮るか・何を見るか・どうなっていれば違反か・なぜ見るかの実行形式で、どの画面にも使える観点とこのエディターに固有の観点を分けて持つ。評価の報告は `_doc/検査報告/` に置く
- [モデル編集のパネルの製品評価 2回目](_doc/検査報告/モデル編集のパネル_製品評価_2回目_2026-12-02.md) — 1回目の指摘が直ったか・残ったか・新しく出たかの比べ、画面の文言の評価、評価の仕組みを作るのに要ること。
- [根5 言葉と情報の作りの分析](_doc/検査報告/根5_言葉と情報の作り_分析_2026-12-16.md) — エディターの画面の語と文・情報の上下・ファイルとプロジェクトの関係の見せ方を Unity と並べ、劣る所15件を原因の層(語・部品・決まり)に分け、直し方の案と直す順と、オーナーが裁定するものと AI が直せるものの分け方を書いた報告。分解員2体の全文は同じ名前のフォルダーにある
- [開いたままの画面のissueの仕分け](_doc/検査報告/開いたままの画面のissueの仕分け_2026-12-16.md) — 開いたままのエディターの画面の issue 31件を、根3・根4・選び直した根・根5 の直しの後の main と照らし、直った・根に乗る・根に乗らないに分けた表と根拠。閉じる候補と画像を見てから閉じる候補、画像で見たい場面、どの根にも乗らないものの原因の一覧を持つ
- [コーディングルール](.claude/規約/コード/共通.md)(ほかに `.claude/規約/コード/` の `分割.md`・`型と誤り.md`・`依存とパス.md`、`.claude/規約/検査とコード健康診断.md`) — Rust版細則。ファイルの分け方・unsafe規律・lint機械強制。開発初日から適用、「雑に書いて後で綺麗にする」は禁止
- 意思決定の経緯: `_doc/開発スレッド/` — 技術選定・却下案・方向転換はここに記録する。セッションの端末書き出し(会話のエクスポート)は `_doc/開発スレッド/端末ログ/` に置く(ログ型・追記のみ)
- 持ち込み素材の記録: `_doc/ブレスト/` — 企画の壁打ちログ・外部レビュー・図の持ち込み素材(ログ型・改稿しない)。エディターのモックアップは `_doc/ゲーム開発用エディター計画/` にある
- [レンダーグラフ](_doc/設計/レンダーグラフ.md) — パス宣言から同期バリアを自動導出するエンジン中核の設計（M5）。仮想リソース・用途・実行モデル・GPU計測・開発用UIの段階導入
- [性能アーキテクチャ方針](_doc/設計/性能アーキテクチャ方針.md) — 性能に大きく影響するアーキテクチャ決定の一覧管理（不可逆な決定 / 後から導入可能な大規模最適化手法と着手条件 / 計測後のみの細かな最適化、の3分類 × 9軸）
- [機能配置の指針](_doc/設計/機能配置の指針.md) — レイヤー責務と、機能を仕組み/方針に分解して配置場所を決める原則。「綺麗に入らない」の定義と、合流点・一意所有による対策
- [イベントループとフレームペーシング](_doc/設計/イベントループとフレームペーシング.md) — 16.6msを誰が作るか（提示モードが主役）、winit所有ループと自前所有ループ（pump_app_events）の2パターン、およびA→Bの移行手順
- [開発ループとコンパイル時間](_doc/設計/開発ループとコンパイル時間.md) — 3層ホットリロード（シェーダー/アセット/パラメータは再コンパイル不要）、部分コンパイルの仕組みと施策（rust-lld等）、コードホットリロードの扉
- [アセット実行時形式](_doc/設計/アセット実行時形式.md) — アセットコンパイラとblitz_engineが共有する版付きバイナリのヘッダー、決定性、互換変換の契約
- [アセンブリと資産とエンジンの後始末の実装の設計](_doc/設計/アセンブリと資産とエンジンの後始末の実装の設計.md) — 部品の接合・資産のコンパイル・実行時形式の後始末(候補18・19・79・80・83)を直す任務の、範囲と禁止事項
- [資産の組み立ての後始末の実装の設計](_doc/設計/資産の組み立ての後始末の実装の設計.md) — チャンク1つ分のシーンの組み立てと焼きの宣言の取り込みの後始末(候補76・77・78・81)を直す任務の、持ち場と禁止事項
- [チャンクストリーミング](_doc/設計/チャンクストリーミング.md) — 大域位置から必要チャンク集合を決め、非同期読込・予算・フレーム反映へ接続するOW2の契約
- [地形とカメラ相対描画](_doc/設計/地形とカメラ相対描画.md) — f64大域座標からf32カメラ相対への座標契約（同一相対フレームの不変条件）と、チャンク単位LOD・スカートによる高さ地形のOW3の設計
- [植生インスタンスと物量計測](_doc/設計/植生インスタンスと物量計測.md) — インスタンス群の所有形・2段階可視判定（シーンとシャドウの別集合）・個体別LOD・直接インスタンス描画と、物量スケーリングの折れ点判定規則のOW4の設計
- [空と日照と遠距離シャドウ](_doc/設計/空と日照と遠距離シャドウ.md) — 時刻の型と天空状態の純関数導出・プリコンピュート大気のベイク済み画像の空パス・露出補正段・多段シャドウ（4距離区分・テクセルスナップ・距離区分別のID区間）のOW5の設計
- [シミュレーション層](_doc/設計/シミュレーション層.md) — 3層構造（表現はドメイン・数学は基盤）と介入モデル
- [世界の形と衝突基盤](_doc/設計/世界の形と衝突基盤.md) — 物理の全分類が共有する形状表現・空間探索・衝突検出の設計正本。全自前の裁定・結果の3層分離（数学層・世界側・ゲーム側）・衝突数学の新クレートblitz_collision・高さ場の物理と描画の三角形化の一致・値と完全性の2軸・複合形状・衝突形状の宣言属性・静的衝突メッシュの階層と、実装順（全10段階）を定める（Issue #1の2026-08-23〜26裁定を正本化）
- [Blenderアセット運用](_doc/設計/Blenderアセット運用.md) — BlenderをAIエージェントに操縦させてアセットを作る運用の契約。ウインドウなし実行起動の形・三角形順の非決定性と成果物の扱い・`assets/`の下のglbを宣言表から参照する仕組み・glTF入力契約の検査項目と根拠・`cargo xtask prop-draw`と`cargo xtask prop-multi-material-draw`で絵に出すまでの経路
- [モデル編集の道具](_doc/設計/モデル編集の道具.md) — ネイティブ版エディターへ足すモデル編集の道具(DCC ツールの役目をエディターの中で受け持つ。層の積み重ねのコアと、モデル編集のパネル・UV のパネル・シーンビューの選択と強調の画面を実装済み。層は箱・面取り・鏡・UV・スキン・シェイプキー・材質を持ち、テクスチャと材質は画像と材質をモデル全体の値として持つ。厚み付けの層・写す操作・ベイク・近似変換・つかんで引く操作などは未実装)の設計正本。機能を6つの軸の部品の組み合わせで作る判断、曲線の正本を点の列にしてスプラインを派生物にする判断、つかんで引く操作の追従の仕方、形の正本を非破壊の層の積み重ねにする判断、属性を層として持ち選択を属性として流す判断、glTF で出し入れする判断、試しの姿勢と変形を層の積み重ねの外で最後に計算する判断、テクスチャと材質をモデル全体の値として層の積み重ねの外に持つ判断、用途ごとの部品、デザイナーの工程の依存の順と最初に通す用途(非破壊の層で机を作る)、見込む変更、実装のときに決めること(名前)を定める
- [モデル編集の道具の第1段の実装の設計](_doc/設計/モデル編集の道具の第1段の実装の設計.md) — モデル編集の道具の第1段(層の積み重ねのコア・ギズモの共有)の実装の境目と進み具合
- [アニメーションの実装の設計](_doc/設計/アニメーションの実装の設計.md) — 骨の姿勢を時刻ごとに置いて再生するアニメーション(大河 #316 の工程6。issue #381)の設計書。モデルの骨格とアニメーションクリップを、複数のキャラクターのプレハブが指す骨格のファイルに持つ判断、骨格のファイルとプレハブをまたぐ参照を保存と取り消しの順に依らず壊さない決まり(骨の識別子を取り消しで戻さない・消した骨の重みの移し先Map)、タイムラインはアニメーションクリップを指すクリップの種類で載せるだけにする判断、作って見る入口を骨格のファイルを映すアニメーションのパネルにする判断、補間の仕方と接線を求める所、姿勢の作業状態を層6が開いている骨格のファイルごとに持つ判断、実行中の姿勢の正本を Animation 世界にする方向、完了の条件と画面の無い入口の筋書き、骨格のファイルの任務と第1の任務の単位の分け方を定める
- [骨格のファイルの実装の設計](_doc/設計/骨格のファイルの実装の設計.md) — issue #381 の任務A(モデルの骨格をプレハブから骨格のファイルへ移す)の設計書。持ち主・元の設計書から決め足したこと(重みを書くコマンドが骨格の読み方を値で持つ・アセットの識別子の表を開いているファイルの管理が持つ・パネルが層6へ送る求め・編集中のタブと開閉の規則)・単位の境目の契約・単位の分け方・兵士の命令・見積もり・検査の計画を定める
- [アニメーションクリップのコアの実装の設計](_doc/設計/アニメーションクリップのコアの実装の設計.md) — issue #381 の任務B(骨格のファイルにアニメーションクリップを足し、補間の式・キーフレームのコマンド・保存・接線・書き出しの形・評価を画面なしで使えるコアとして作る)の設計書。接線を毎秒の変化率で持ち、式が区間の長さを接線に掛けること・符号をそろえた値とループの継ぎ目のキーを書き出すこと・時刻を、タイムラインの整数の時間差を包んだ型で持つこと・評価が必ず書き出しの形を通ること・区間を探す部分を置くクレート・単位の境目の契約・5つの単位の命令とモデル・見積もりを持つ
- [アニメーションの画面側の任務Aの実装の設計](_doc/設計/アニメーションの画面側の任務Aの実装の設計.md) — issue #381 の任務A(画面側。姿勢とアニメーションの状態を、モデル編集のパネルの値から層6の骨格のファイルごとの持ち主へ移し、選んでいない形にも見せる姿勢を当てる)の設計書。判断A1〜A8・単位の境目の契約・2単位の命令・設計ゲートの宣言表・任務B と任務C への引き継ぎを持つ
- [アニメーションの画面側の任務Bの実装の設計](_doc/設計/アニメーションの画面側の任務Bの実装の設計.md) — issue #381 の任務B(画面側。タイムラインのパネルの目盛り・時間軸の視点・再生位置のつまみを層4へ移して再生のボタンを足し、層5にアニメーションのパネルの値と木と操作の変換を作る)の設計書。判断B1〜B6(時間軸の部品・つまみと Esc・状態の変え方の4つの選択肢・パネルの形・姿勢を見せるかとキーフレームを置ける時刻の1か所・操作契約)・単位の境目の契約・2単位の命令・設計ゲートの宣言表・任務B1 と任務B2 への割り方を持つ
- [実行用のアニメーションクリップと評価の実装の設計](_doc/設計/実行用のアニメーションクリップと評価の実装の設計.md) — issue #381 の任務C1(エンジンのアニメーションクリップの型と評価を、エディターの書き出しの形に合わせて1つにする)の設計書。時刻を整数のフリックのまま持つことと区間探しを `blitz_timeline` に1つ置くことの設計裁定・glTF と古い版の写し方・シーンの実行時形式の版8・一致の確かめ・設計ゲートの宣言表と衝突カード・単位の境目の契約・7つの単位の命令とモデル・見積もりを持つ
- [骨格の実行用の形とプレハブの形式版2の実装の設計](_doc/設計/骨格の実行用の形とプレハブの形式版2の実装の設計.md) — issue #381 の任務C2(骨格のファイルをエンジンが読む骨格の実行用の形にし、プレハブの実行時形式を形式版2へ上げてスキンの形に頂点の重みを持たせる)の設計書。候補 848・850 の直し・骨格の実行用の形と種別10・関節の列の照合とどこにも無い骨の重みと骨格の空間の3つの契約・プレハブの形式版2と書き出しの重みの写し・設計ゲートの宣言表と衝突カード・単位の境目の契約・4つの単位の命令とモデル・見積もりを持つ
- [骨格のファイルのベイクとエディターとの一致の実装の設計](_doc/設計/骨格のファイルのベイクとエディターとの一致の実装の設計.md) — issue #381 の任務D(骨格のファイルをエンジンの骨格の実行用の形へ変換するベイクを足し、エンジンで読み戻した評価と変形がエディターと一致することを書き捨ての example で検査する)の設計書。候補 869 の直し(関節の列を1か所に)・ベイクの置き場所と変換の仕方・骨の無いファイルと失敗の型・一致の比べ方(ビットで比べるものと差の大きさで比べるもの)・題材・関節の列の照合の筋書き・設計ゲートの宣言表と衝突カード・単位の境目の契約・2つの単位の命令とモデル・見積もりを持つ
- [パーツとゲームの物の木](_doc/設計/パーツとゲームの物の木.md) — エディターで物を作るときに使う根付き木(ゲームオブジェクトの木)の設計正本。プレハブ(旧モデルのファイル)・ゲームオブジェクトの3種類・木の不変条件・ローカル変換とワールド変換・最小のコマンド・層と依存の向き・木の一覧のパネルとシーンビュー・実行用のデータ構造へのコンパイル・コンポーネントとゲームの物の型・公開パラメータ・段階(issue #373 が第1段階・第2段階・第10段階を扱う)
- [パーツとゲームの物の木の実装](_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md) — 設計正本の第1段階・第2段階の実装(issue #373)の作戦と単位の境目の契約。同じフォルダーに、下調べと、単位ごとの命令がある
- [パーツとゲームの物の木の実装の任務B](_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md) — 第10段階のコンポーネントとゲームの物の型を実装する作戦と、単位の境目の契約
- [パーツとゲームの物の木の実装の任務Bの下調べ](_doc/設計/パーツとゲームの物の木の実装/任務Bの下調べ.md) — 第10段階の実装の前提となる、目録・プレハブ・インスペクターに関係する既存コードと設計の調査結果
- [基本形の実装の設計](_doc/設計/基本形の実装の設計.md) — 設計正本 `パーツとゲームの物の木.md` の第4段階(元の形の層の円柱・球・平面と、木の一覧の「足す」のメニュー)の任務D の設計書。要素の識別子を「元の形の要素の位置」へまとめる決めと、単位の境目の契約と、単位ごとの命令を持つ
- [glTFの取り込みの実装の設計](_doc/設計/glTFの取り込みの実装の設計.md) — 設計正本 `パーツとゲームの物の木.md` の第5段階(glTF の取り込み)のうち、画面を持たない部分の任務F1 の設計書。取り込みのクレート `blitz_gltf_import` の持ち主と依存、部分木を持ち込むコマンドと形をこのゲームオブジェクトだけのものにするコマンド、取り込んだメッシュを持つ元の形の層と識別子と保存、継ぎ目のまとめ・鏡写し・材質と画像の扱い、単位の境目の契約と命令、F2 へ渡すことを持つ
- [glTFの画面からの取り込みの実装の設計](_doc/設計/glTFの画面からの取り込みの実装の設計.md) — 設計正本 `パーツとゲームの物の木.md` の第5段階のうち、画面から取り込む入口の任務F2 の設計書。木の一覧の「glTF から取り込む…」の入口・層4のファイルを選んで隣の参照を読む口・選んだフォルダーの外を読まない決まり・形ごとの共有の数の控えと表示・「この物だけのものにする」のボタン、単位の境目の契約と命令を持つ
- [プレハブの実行用のデータ構造へのコンパイルの実装の設計](_doc/設計/プレハブの実行用のデータ構造へのコンパイルの実装の設計.md) — 設計正本 `パーツとゲームの物の木.md` の第7段階(プレハブを実行用のデータ構造へコンパイルする書き出し)の任務G の設計書。動く部分木の根の決め方・根の置き方の持ち方・形をエンジンのメッシュにする変換を画面と共有するクレート・まとめ方の閾値とその測り方・実行時形式の種別9「プレハブ」・単位の境目の契約と単位ごとの命令を持つ
- [プレハブのインスタンスの実装の設計](_doc/設計/プレハブのインスタンスの実装の設計.md) — 設計正本 `パーツとゲームの物の木.md` の第6段階(プレハブのインスタンス・参照の閉路の確認・参照先を開いて描くこと)の任務の設計書。参照の表の持ち主・読み込みで閉路を断らずたどる所が止まること・参照先を開いて閉じる決まり・インスタンスの展開と描き方・設計ゲートの宣言表と衝突カードの置き場・単位の境目の契約と単位ごとの命令を持つ
- [プレハブの公開パラメータの実装の設計](_doc/設計/プレハブの公開パラメータの実装の設計.md) — 設計正本 `パーツとゲームの物の木.md` の第8段階(公開パラメータ・差し込み口・型を受け継ぐこと・別設定のプレハブ・切り離し)の任務の設計書。公開パラメータにできるものと値の持ち方・値の当て方と型を求める規則の置き場・アセットの要約・照らし合わせで示す問題・インスペクターの見せ方・設計ゲートの宣言表と衝突カードの置き場・単位の境目の契約と単位ごとの命令を持つ
- [プレハブのインスタンスの書き出しの実装の設計](_doc/設計/プレハブのインスタンスの書き出しの実装の設計.md) — 設計正本 `パーツとゲームの物の木.md` の第9段階を任務に切る案と、その最初の任務(プレハブのインスタンスを値を当てて展開し1つの実行用のプレハブへ焼く・インスタンスのたどりをコアの1か所にする・種別9の形式版3)の設計書
- [実行中のプレハブの出し入れと描画の実装の設計](_doc/設計/実行中のプレハブの出し入れと描画の実装の設計.md) — 第9段階の任務2(2a 実行の側・2b 書き出しの側)。ゲームのコードが実行中にプレハブを出して消し、出したコピーを描画束で描くこと、プロジェクトのプレハブを種別9 へベイクしてカタログに載せること、種別9 のメッシュの表とテクスチャの表
- [ミュシャ風の部品とお知らせと留めたインスペクターの実装の設計](_doc/設計/ミュシャ風の部品とお知らせと留めたインスペクターの実装の設計.md) — #503 の分担で homedesktop が受け持った直し(ミュシャ風と標準の部品の種類と状態・植物の区画・お知らせの重ね方と種類と寿命とログ・JSON の読めない理由の文・終えるときの未保存の問い・骨格の欄・置いた建物への寄せ・プレハブの間の世界の描画・棚の場面・留めたインスペクター)の任務の設計書。持ち主・境目の契約・13の単位の範囲と順と命令・ほかの PC と重なるファイル・見積もりと任務の割り方・進み具合を持つ
- [物のモードの実装の設計](_doc/設計/物のモードの実装の設計.md) — ゲームオブジェクトの木の第3段階の前半(物のモード・光線で選ぶ・全部の形を材質付きで描く・Tab とボタンの切り替え・選んだ物の見せ方)の任務E1 の設計書。持ち主・単位の境目の契約・単位ごとの命令がある
- [ゲームオブジェクトのギズモの実装の設計](_doc/設計/ゲームオブジェクトのギズモの実装の設計.md) — ゲームオブジェクトの木の第3段階の後半(物のモードで選んだゲームオブジェクトをギズモで動かす・回す・大きさを変える)の任務E2 の設計書。ギズモの操作の種類の持ち主・軸の向き・剪断を含む親の扱い・ドラッグの対象の列挙・仮の置き方・編集中のタブと選びの規則・単位ごとの命令がある
- [モデル編集の道具の第2段](_doc/設計/モデル編集の道具の第2段/作戦の案.md) — モデル編集の道具の第2段(選択とグループ・手作業の箱・面取り・当て直し)の作戦の案。参謀長の反論と、任務ごとの設計書(`任務1aの設計.md` など)を同じフォルダーに置く
- [モデル編集の道具の骨格とスキンウェイト](_doc/設計/モデル編集の道具の骨格とスキンウェイト/作戦の案.md) — モデル編集の道具に骨格とスキンウェイトを足す作戦(issue #338)の作戦の案。参謀長の反論と、任務ごとの設計書(`任務1aの設計.md` など)を同じフォルダーに置く
- [モデル編集の道具の UV の展開](_doc/設計/モデル編集の道具のUVの展開/作戦の案.md) — モデル編集の道具に UV の層・6方向への投影・UV のパネルを足す作戦(issue #340)の作戦の案。下調べ(`下調べ.md`)と、作戦全体の公開の口と単位ごとの完了の条件を決める設計書(`境目の契約の設計.md`)を同じフォルダーに置く
- [モデル編集の道具のシェイプキー](_doc/設計/モデル編集の道具のシェイプキー/作戦の案.md) — モデル編集の道具にシェイプキーの層・5つのコマンド・層の一覧の欄とつまみ・シーンでの頂点の編集を足す作戦(issue #314)の作戦の案。下調べ(`下調べ.md`)と、公開の口と単位ごとの完了の条件を決める設計書(`境目の契約の設計.md`)と、名前の付け替えの記録(`任務R3の設計.md`)を同じフォルダーに置く
- [モデル編集の道具のテクスチャと材質](_doc/設計/モデル編集の道具のテクスチャと材質/作戦の案.md) — モデル編集の道具に画像(区画ごとの共有の列で持ち、モデルに埋めて保存する)・材質と材質の層・UV のパネルから塗るブラシ・シーンビューの材質と画像の表示を足す作戦(issue #344)の作戦の案。目的・単位の順と大きさ・検査の計画・性能の測り方と画面の無い筋書きを持つ。下調べ(`下調べ.md`)を同じフォルダーに置く
- [モデル編集の日本語とパネルの作り直し](_doc/設計/モデル編集の日本語とパネルの作り直し/作戦の案.md) — モデル編集のコードの日本語を Gemini に書き換えさせる任務と、「形の層の一覧」のパネルを作り直す任務の作戦の案。参謀長の反論と、任務ごとの設計書を同じフォルダーに置く
- [モデル編集のパネルの作り直しの設計(任務B)](_doc/設計/モデル編集の日本語とパネルの作り直し/任務Bの設計.md) — 「形の層の一覧」のパネルを、初めて開いた人が画面だけで使える形に作り直す設計書。今の画面の問題と原因・新しいパネルの形と判断・単位の境目の契約・説明書の 2.12 の新しい文・単位の分け方と命令・進み具合を持つ。参謀長の反論(`任務B1_参謀長の反論.md`)を同じフォルダーに置く
- [パネルの場面ごとに画面を撮るスクリプトの設計(任務C1)](_doc/設計/モデル編集の日本語とパネルの作り直し/任務C1の設計.md) — 「形の層の一覧」のパネルを正準の一仕事のとおりに OS の入力で進め、場面ごとに画面を撮る `scripts/パネルの場面を撮る.py` の設計書。場面の一覧・押す位置の表の持ち方・利用者ごとの設定の戻し方・進み具合を持つ
- [モデル編集のパネルの2回目の製品評価の設計(任務C3)](_doc/設計/モデル編集の日本語とパネルの作り直し/任務C3の設計.md) — 撮る場面を15へ足し、1回目と同じ問いで評価し直し、画面の文言を評価し、評価の仕組みの材料を集める任務の単位と進み具合。
- [モデル編集の道具のテクスチャと材質の境目の契約の設計](_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md) — 同じ作戦(issue #344)の判断(画像の持ち方・保存と符号化の使い回し・自動保存・履歴の大きさの上限・ブラシの計算・描画の編集する画像)と、単位ごとの公開の型と署名・書くファイル・完了の条件と、見込む変更を決める設計書
- [モデル編集の保存と開く速さ](_doc/設計/モデル編集の保存と開く速さ/作戦の案.md) — 写真に近い画像を多く持つモデルのファイルを、開くときと Ctrl+S で保存するときに、ファイルの大きさに比例して読み書きしないようにする作戦(仕事の候補 409・410・412)の作戦の案。目的・任務の分け方と大きさ・確かめの計画を持つ
- [開く読み方の実装の設計](_doc/設計/モデル編集の保存と開く速さ/開く読み方の実装の設計.md) — 同じ作戦の、容れ物のファイルを開くとき件の構造を先に読み、生きている塊だけを読む形の判断と境目の契約を決める設計書
- [明示の保存を末尾へ足す実装の設計](_doc/設計/モデル編集の保存と開く速さ/明示の保存を末尾へ足す実装の設計.md) — 同じ作戦の、明示の保存で利用者のファイルの末尾へ変わった塊だけを足し、足す前に同じファイルかを確かめる形の判断と境目の契約を決める設計書
- [保存した後も自動保存を足し続ける実装の設計](_doc/設計/モデル編集の保存と開く速さ/保存した後も自動保存を足し続ける実装の設計.md) — 同じ作戦の、保存済みになっても自動保存のファイルを消さず、保存済みのときの名前で持って次のコマンドで足し続ける形の判断と境目の契約を決める設計書
- [保存の残りと性能の残り](_doc/設計/保存の残りと性能の残り/作戦の案.md) — 仕事の候補の一覧の束「モデル編集の性能の残り」と、PR #351 の後に残した保存の行を通す作戦の案。目的と終わりの状態・任務の分け方(P1 の保存の残り、P2 の計算の使い回し)・性能の予算と測り方を持つ
- [保存の残りの実装の設計](_doc/設計/保存の残りと性能の残り/保存の残りの実装の設計.md) — 同じ作戦の任務P1の、仕事の候補の一覧の行419・420・423 を通すための単位の境目の契約と兵士への命令を決める設計書
- [計算の使い回しの設計](_doc/設計/保存の残りと性能の残り/任務P2の設計.md) — 同じ作戦の任務P2の、仕事の候補の一覧の行386・408 の計算の使い回しを直し行385 を測る形の判断と、位相つきメッシュの公開のメソッドを増やさない判断を決める設計書
- [マルチマテリアルと材質境界](_doc/設計/マルチマテリアルと材質境界.md) — 1メッシュ複数マテリアルの入力契約(scene v4)・可視ID列は個体のまま描画発行段でプリミティブ展開する契約・材質3軸(シェーディングモデル/特徴集合/表面描画状態)と2段キーの設計(段A契約・形式/段BのCPU描画入力/段CのGPU描画/段Dのバッチ・計器/段EのBlender実アセット受入まで実装済み)。2026-08-22に2つ目のシェーディングモデル`地表の層の重ね合わせ`(4層のタイルを重みで混ぜて反射率を作る選択肢)を足し、材質テクスチャ役割を3つから8つへ・材質レコードを96バイトへ広げた
- [放射輝度問い合わせ階層](_doc/設計/放射輝度問い合わせ階層.md) — シェーディングが光を得る問い合わせ境界。直接光・間接放射輝度場・局所可視性の3契約と供給元非加算原則、IBL(順3)からプローブGI(順6)へ捨てずに進む移行境界の設計(IBL・自動露出・局所可視性まで実装済み=順3完了。プローブGI(順6)は未実装)
- [時間再構成](_doc/設計/時間再構成.md) — 標本の位置をフレームごとに1画素未満だけ動かし、過去のフレームの結果を混ぜて標本数を時間の方向から補う方式の設計。2026-08-08のオーナー裁定で絵の様式を写実志向へ確定した後の着手であり、画素内ずらしの注入地点・動きベクトルの座標規約・履歴画像の持ち方と無効化・パスの挿入位置・世界宣言の第4軸・純関数層・検収戦略と、段1から段4までの段割りを定める(全段階実装済み。2026-08-08の絵の目視合格と2026-08-09の予算制定で順2の節目として完了)
- [テクスチャのブロック圧縮と縮小段生成](_doc/設計/テクスチャのブロック圧縮と縮小段生成.md) — テクスチャを4x4のブロック単位で符号化した形式で格納し、縮小段をアセットコンパイラが焼き、その2つを運ぶ実行時形式の版(scene v5)を足す順4の設計。初版のブロック圧縮の対象をベースカラーのBC1だけへ絞る根拠・格納形式の判別共用体の配置場所・符号化器の自作・縮小段のオフライン生成と全整数での決定性・機材要件・カタログ版3への容量メタデータの意味の変更・テクスチャ格納の方式をコンパイルの呼び出し側が渡す契約・検収戦略と段1から段5までの段割りを定める(全段実装済み。2026-08-09の絵の目視合格と同日の定点で着手順4のアセット形式整備として完了。容量の効果は`_doc/計測/ブロック圧縮の容量効果_2026-08-09.md`)
- [GPU資源束縛の分離と索引化](_doc/設計/GPU資源束縛の分離と索引化.md) — フレームのシェーダー定数バッファの解体と束縛頻度による4セット・ディスクリプタ索引の最小機能集合・資源表世代と材質GPU参照の世代拘束・無画素差の移行6境界の設計(デバイス能力段・フレーム定数分離段・データ表段・索引材質段・照明問い合わせ段・マルチマテリアル段D/PSO段まで実装済み。順3のIBL/問い合わせ資源から先は未実装)
- [ゲーム制作アーキテクチャ](_doc/設計/ゲーム制作アーキテクチャ.md) — 「このエンジンでゲームをどう作るか」の設計正本。層の切り方（エディタはゲームの上位ではなくコンテンツの正本の編集者として並ぶ）、ゲーム更新の固定刻みと時間源の決定性、実体の持ち方をエンジンが強制しない方針、世界の宣言のデータ駆動化、動く個体はゲーム状態が正本で描画へ毎フレーム供給する形、地図の正本と高さ場の実行時参照、エディタの操作コマンド層(画面は2026-10-04にRustネイティブへ移すと決定)、世界実行とゲームの規則、ゲーム世界の物を汎用の GameObject で表さず具体型で表すこと(Find を作らない理由とIDの3つの用途を含む)など14件の設計判断と、オーナーが確定したクソゲー1本目の仕様・ブレス オブ ザ ワイルド級の能力検証の方式と既知の壁3つ・第1段階で作る10項目とやらないこと6件を定める（2026-08-09確定）。`_doc/設計/ゲーム制作アーキテクチャ.md`「第1段階の完了」節が2026-08-10時点の到達点・遊び方・繰り返し書いた配線の記録・第2弾への申し送りを持つ（10項目すべて実装済み。遊ぶ入口は`cargo xtask play-fox-tour`）
- [ゲームEsca 設計正本](_doc/設計/Esca/設計正本.md) — ゲーム『Esca』のコンセプト・テーマ・登場人物の構図と、設計解釈マーカー(blitz_design)を使った型契約(状態を値で受け取るM状態遷移関数と状態遷移成功結果と状態遷移失敗結果・引数DTOの名前付き引数様式・シナリオ層とメカニズム層の分離・身体規則と空間制約の直交化・検証付き生成)、および第1段階から第4段階までの展開の段割りを定める
- [設計オントロジー](_doc/設計/設計オントロジー.md) — 共通設計語彙クレート`blitz_design`の設計正本。状態遷移の理論(因果モデル・状態遷移系とイベント伝播系の二層・イベント反応)、オントロジーの層(値・存在の意味/因果モデル上のデータの役割/関数境界の役割/処理の役割/時間と寿命の関係/アーキテクチャの関係)、共通のマーカーへ昇格させる前の受理テストと共通のマーカーにしない概念(設定・仕様・方針・仕組み・変換)、設計解釈マーカーの4つの軸(データの役割・存在の分類・変更可能性・関数境界の役割)の一覧と共通契約(`MModelState: M不変Data`のオーナー裁定・`MCommand`はenum・`MStateMachineReadOnlyInput`はstruct・`M不変Data`は自己変更しない・所有権を受け取って新しい値を返すことは自己変更ではない)、存在の分類と変更可能性(値オブジェクト・エンティティ・エンティティ識別子・不変エンティティ・可変エンティティ。互いに直交する4つの軸と排他の分類と機械検証の範囲。2026-09-20のオーナー裁定)、関数境界の役割(`MParameter`・`MOptions`・`MResult`)、射影と解釈の関数型(境界付きのnewtype。`const`の静的宣言で関数が役割を満たすことをコンパイラに確かめさせる)、状態遷移関数(状態を値で受け取り、失敗のときは受け取った状態を状態遷移失敗結果に入れて返す)と状態遷移成功結果と状態遷移失敗結果をEscaへ残す理由、Update型のEventの語彙(出来事の生成・配送・解釈・要求)とObserver系の語彙との対応表、法則E1〜E8、機械判定すること・しないこと、出来事のコメントの書き方、依存の白リストと`cargo xtask conform`の設計オントロジーの検査が見る範囲を定める(Issue #137の2026-09-18・2026-09-19オーナーのコメントを正本化)。第6節から第11節は設計の検証を定める。関係の3つの高さ(仕様の関係・設計の関係・プリミティブな関係)と仕様の関係の3つの種類(並べて決まる関係・規則で決まる関係・状態遷移)・分類と公理・プリミティブな宣言と定義の式と設計関係グラフ(第6節。Issue #193)、ドメインモデルとアプリケーションモデル(第7節)、命題と原子命題(第8節)、検証器と証拠と網羅性の非対称(第9節)、状態遷移モデルと到達可能性(第10節)、設計の受理(第11節)を持つ
- [ゲーム世界の個体と個体構成要素](_doc/設計/ゲーム世界の個体と個体構成要素.md) — ゲーム世界がどの種類の個体を持ち、その状態を誰が正本として所有するかの設計正本。プレイヤーからVRの身体部位までの16のものについて状態と能力の正本所有者を決めた86行の表と、そこから集めた個体構成要素の候補38件の正本所有者と更新の工程の表を持つ。あわせて、個体構成要素という型と自前ECSの基盤との契約26件を先に全部挙げてから配置場所を決める順序を踏み、標識だけのtraitが1つ立ち機能を持つtraitが1つも立たないという結論を出す。位置は1種類ではなく正本所有者の違いを型の違いにする原則、世界全体で1つしかない状態を個体へ偽装しない原則、分類の標識を乱造しない原則を定め、節「基盤へ渡す要求」に12件の要求を持つ(Issue #48の2026-09-04と2026-09-05のオーナー裁定を正本化)
- [ゲーム世界の個体群の基盤](_doc/設計/ゲーム世界の個体群の基盤.md) — ゲーム世界の個体群を実装するクレート`blitz_ecs`の層と依存の向きと設計判断の正本。独立したクレートと依存の白リストによる機械強制を定める。実行時個体IDは添字と世代の組であり、生存台帳が3状態で管理する。格納先は疎な集合であり、利用者の構造体のフィールドとして持つ(型の違う格納先を1つにまとめて持つ仕組みは持たない)。個体構成要素の標識は`trait`1つである。問い合わせは、昇順の走査と2つの走査の突き合わせで足りる。構造変更は、型付きの予約へ積み、セッション型`構造変更の反映の途中`で反映する。格納先の組はマクロで配線する。疎な集合の計測も含む9つの判断と、やらないことと、基盤へ渡す要求12件との対応を定める
- [時間の規律](_doc/設計/時間の規律.md) — ゲーム世界の時間の進め方の設計正本。基本刻み1/60秒の維持・通常プレイの実時間の蓄積による固定更新への移行・一描画で進める刻み数の上限を外から注入する時間進行方針・上限を越えて貯まった実時間の破棄・固定刻みの必須処理を打ち切らない規律と時間意味の4区分・供給値だけの描画補間・物理内部の細分の規律4条・決定性3種と「決定性の保証」の節の必須化・一描画と一刻みの分離の9判断を定める(Issue #2の2026-09-01オーナー裁定を正本化。便1の実時間の蓄積と便2の描画補間は実装済みで、便3の内部細分は最初の利用者の着工まで未着手)
- [キャラクターの移動とカメラ](_doc/設計/キャラクターの移動とカメラ.md) — プレイヤーの胴体が世界の形の上をどう動き、三人称カメラが世界の形をどう避けるかの設計正本。層の定義(意味付けはblitz_game、配線はblitz_app、事実はblitz_engine)・世界の形を尋ねる口・胴体カプセル・移動状態の2枝・掃引と滑りの反復・接地判定と斜面・段差の持ち上げ・入力の3層・カメラの2系統・遮蔽の回避と復帰・表示距離・時間意味・性能予算・決定性の保証・実装順(第1段階カメラ→第2段階胴体の移動)を定める(Issue #3の2026-09-01オーナー裁定を正本化。第1段階のカメラと第2段階aの胴体の移動(掃引と滑りの反復・接地判定・落下・ジャンプ・走る)は2026-09-02に実装済みであり、第2段階bの段差の持ち上げは未着手)
- [XPBD共通拘束基盤](_doc/設計/XPBD共通拘束基盤.md) — 剛体・関節・線状物理・面状物理・体積弾性体が共有する拘束の数学を、既存の布から縦切りで本来のXPBDへ移し他の拘束族へ広げる設計正本。XPBDの標準形の正典・単位を持つ型・自由度の2系統・拘束族ごとの密なバッチ・ラグランジュ乗数の寿命・固定と掴みの拘束化・GPUの並列方式の実測選定・一刻みの工程・レイアウトの契約・公開APIの規律の10判断と、実装順(Issue #34〜#43)を定める(Issue #5・#8・#33の2026-09-01オーナー裁定を正本化)
- [タイムラインと物理の小さな後始末の実装の設計](_doc/設計/タイムラインと物理の小さな後始末の実装の設計.md) — タイムラインと衝突の小さな後始末(候補33・34・36・37・84・85)を直す任務の、現物との照合の結果と単位の分け方
- [剛体の状態と接触](_doc/設計/剛体の状態と接触.md) — 変形しない動的物体(剛体)が持つ状態と時間発展と、世界の形や他の剛体と触れたときの運動の設計正本。XPBD共通拘束基盤の上に載り世界の形と衝突基盤を消費する。剛体力学の `blitz_sim` への配置と `blitz_collision` への依存・状態の4群と運動種別の列挙・重心と単位四元数の配置・質量特性の検証・単位を持つ力学の型・一刻みの作用の蓄積器・姿勢自由度の予測と一般化逆質量による補正と速度の再構成・接触拘束の一時のバッチ・非貫通と静止摩擦の位置拘束・反発と動摩擦の衝撃・混合則・接触の履歴・接触島と休止・基本刻みの細分・連続衝突の方針・極端条件の目録・GPUレイアウトの契約・公開APIの規律の23判断と、実装順(Issue #39〜#43)と未決定の事項6件を定める(Issue #7の2026-08-28と2026-09-01のオーナー裁定とIssue #5の横断裁定を正本化)
- [ネイティブ版エディター基盤](_doc/設計/ネイティブ版エディター基盤.md) — ゲーム開発用エディターのRustネイティブ版(画面はSengenEgui、エンジンのウインドウとVulkanの描画の上に載せる)の設計正本。エンジン・エンジンのアプリのウインドウ・見え方の描画入力の組み立て(クレート `blitz_appearance`)・基盤のコアと画面・道具のコアと画面・実行ファイル・画面なしの入口の層と依存の向き、ゲームの実行ファイルがエディターを知らないこと、道具をコアと画面に分けること、ブラウザ版のデータを移行しないこと、エンジン側の準備を性能計測つきの単独作業にすること、シーンビューの最初の構図、SengenEguiへ部品を足す方針、移植の順、エディター基盤のコアが取り消しの材料の形を決めず道具のコアが変更前の情報を返すことなどの判断と、チャンク編集の道具の約束(保存の形・通しの自動テスト・画面の構成と各機能の計算の規則と見た目の値・層ごとに新しく要るもの・実装を並列に分ける切れ目)を定める
- [試遊](_doc/設計/試遊.md) — エディターからゲームを起動して遊ぶ方式の設計正本。ゲームのコードを薄いDLL(ゲームの部分だけを入れ、エンジン・描画・標準ライブラリ・`log` はエディターと共有する1つの DLL から使う DLL)にしてエディターと同じプロセスで動かす第一候補の方式、ゲームビューとシーンビューが同じ1つの世界を描くこと、開発中のビルドと配布するゲームのビルドの組み方の違い、再生中のインスペクターへの見せ方を trait で取り決めて feature `editor` で本番から外すこと、エディターがゲームの失敗を止められる範囲、試作で確かめた事実、未決の項目と推奨を定める
- [試遊のDLLの実装の設計](_doc/設計/試遊のDLLの実装の設計.md) — 試遊の任務1b-2。エンジンの共有DLLとゲームのDLLのクレート・読み込み器・ビルドの記録のクレートの持ち主と依存の向き、境目の契約(再生の選択肢の値・ゲームのDLLの入口・読み込み器の公開メソッド・開発中のビルドフォルダーとビルドの記録・本番のビルドに入れないものの扱い)、判断、単位の分け方と進み具合を定める
- [試遊のホストの部品の実装の設計](_doc/設計/試遊のホストの部品の実装の設計.md) — 試遊の任務1b-3b-A。単独で起動したときにゲームを動かすホストの部品(入力層・ゲーム画面の板を描く関数・シーンの既定から再生の構成値を組む口)を、エディターも使えるクレートへ移すときの持ち主と依存の向き、境目の契約、エディターの再生の章で決めた振る舞い、単位の分け方と進み具合を定める
- [試遊のエディターの再生の実装の設計](_doc/設計/試遊のエディターの再生の実装の設計.md) — 試遊の任務1b-3b-B。エディターの再生(再生の層の取り決めと feature の分かれ目・再生の状態・再生を始める前の手順・再生中の描画・ゲームへの入力の振り分け・panic を捕まえる層・編集の受け付けと門・ゲームビューのパネル・並べ方の保存形式)の持ち主と依存の向き、境目の契約、見込む変更、単位の分け方と進み具合を定める
- [試遊の編集した世界の再生の実装の設計](_doc/設計/試遊の編集した世界の再生の実装の設計.md) — 試遊の任務1b-4。保存していない編集を含む編集中の世界を書き出して再生へ渡す(遊べる世界の宣言・再生のための書き出しのクレート・再生を始める前の手順の書き出し・遊ぶ世界の分かれ・トレイト `再生の層` に足すもの)の持ち主と依存の向き、境目の契約、見込む変更、オーナーの裁定を受ける製品の判断、単位の分け方と進み具合を定める
- [試遊の再生中の世界のインスペクターの実装の設計](_doc/設計/試遊の再生中の世界のインスペクターの実装の設計.md) — 試遊の任務2。再生中の世界をインスペクターで読み書きする(判断4 の具体化・見せる物の一覧と書き込みの命令・世界実行の契約・ゲームの feature `editor`・再生の層と層4のインスペクター・後で直すの33・34・38 の整理)の境目の契約、見込む変更、オーナーの裁定を受ける製品の判断、単位の分け方と進み具合を定める
- [エディターのWeb配信基盤](_doc/設計/エディターのWeb配信基盤.md) — ネイティブ版エディターの実行ファイルが、ブラウザ(PC とスマホ)で使う道具の画面(物語編集・仕様編集)を配信し、ブラウザの操作をネイティブの操作と同じ入口(層3の開いている編集ファイル)へ届ける仕組みの設計正本。編集ファイルの持ち主がイベントループの1か所であること、道具を知らないWebゲートウェイと道具の通信の変換、コマンド型と文書保管型の2種類の道具のコア、保存の形・編集ファイルの型・素データの3つの型の変換の流れ、待ち受け範囲とポートの3方式と接続の検査、再接続、全道具の狭い画面への対応、実装段階を定める
- [エディターのWeb配信基盤の第1段の実装の設計](_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md) — Web配信基盤の第1段(道具を持たない骨組み)を単位に分けて兵士へ渡す任務の設計。持ち主と依存の向き・道具の通信の変換の trait と入口の契約・単位の分け方と完了の条件・回帰テストを定める
- [エディターのWeb配信基盤の第2段の実装の設計](_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md) — Web配信基盤の第2段(ブラウザのシェル・型の生成・Web の画面の配置)を単位に分けて兵士へ渡す任務の設計。生成した型と確認用の道具のクレート・道具のページの契約・幅の区分と再接続・Web の画面フォルダーと配信・検証の手順・単位の分け方を定める
- [エディターのWeb配信基盤の第3段前半の実装の設計](_doc/設計/エディターのWeb配信基盤の第3段前半の実装の設計.md) — Web配信基盤の第3段前半(物語編集の道具のコア `blitz_story_editing_core` と道具の通信の変換 `blitz_story_editing_web`)を単位に分けて兵士へ渡す任務の設計。持ち主と依存の向き・物語帳の型と保存の形・道具の通信の変換と通信の形・単位の分け方を定める
- [エディターのWeb配信基盤の第3段後半の実装の設計](_doc/設計/エディターのWeb配信基盤の第3段後半の実装の設計.md) — Web配信基盤の第3段後半(物語編集の道具のブラウザのページ)を単位に分けて兵士へ渡す任務の設計。シェルが送る基準をページの映した版にそろえて映し終えてから適用したを返すこと・物語編集のページの送り方の7つの規則と画面・ウインドウを閉じるときの Web の未保存の問い・確認用の道具を消すこと・単位の分け方を定める
- [エディターのWeb配信基盤の第4段の実装の設計](_doc/設計/エディターのWeb配信基盤の第4段の実装の設計.md) — Web配信基盤の第4段(仕様編集の道具のコア `blitz_spec_editing_core`・道具の通信の変換 `blitz_spec_editing_web`・ブラウザの仕様編集のページ)を単位に分けて兵士へ渡す任務の設計。持ち主と依存の向き・保存の形と編集ファイル・素データ・単位の分け方を定める
- [エディターのWeb配信基盤の第5段の実装の設計](_doc/設計/エディターのWeb配信基盤の第5段の実装の設計.md) — Web配信基盤の第5段(受入)のうち実機の確認の前に済ませる部分(異常終了からの復旧の自動保存のファイル・物語帳と章の部分構造への作り直し・第三者のライセンス表示・使い方の文書)を単位に分けて兵士へ渡す任務の設計。自動保存のファイルの保存先・書く時期・問う時期・捨てる時期を決める
- [ネイティブ版エディターのログ](_doc/設計/ネイティブ版エディターのログ.md) — ネイティブ版エディターのログの設計の正本。ログの保存先・寿命・panic の記録・`eprintln!` の置き換えの順序・見込む変更・限界を定める
- [パスの宣言](_doc/設計/パスの宣言.md) — ファイルとディレクトリのパスをどこでどう書くかの設計正本。基底の型(ディレクトリ名・ファイル名・拡張子・相対と絶対のパス)・宣言のマクロ `パスの木!`・ルートの作り方・規約と、移行の現在地(Issue #224)
- [ネイティブ版エディターの使い方](_doc/設計/ネイティブ版エディターの使い方.md) — ネイティブ版エディターの振る舞いの唯一の正本(最終形の説明書。インターフェースの文書。草案で、オーナーの動作確認待ち)。利用者向けの説明書であり、エディターが最終的にどう振る舞うかを、Unity のマニュアルのエディターの部分に倣った章立て(起動した直後・ツールバーと「すべての機能」の一覧を含む画面の構成・シーンビューの操作・道具ごとの使い方・選んだものの操作・ファイルの扱い・キーの近道の一覧)で書き、キーの近道ごとの画面の入口と、全部の行に違う理由を添えた Unity との対応表を持つ。パネルの置き直し・別のウインドウ・複数のシーンビュー・平行投影と簡単な描き方・パネルの並べ方の保存は実装してある。実装はこの文書に合わせる
- [画面の文を誤りとログの文から分ける実装の設計](_doc/設計/画面の文を誤りとログの文から分ける実装の設計.md) — issue #671(根5 の直し B)の設計書。お知らせ欄とパネルの注意の行へ誤りの型の Display が届く道を型で止め、お知らせを起きたこと・理由・次にすることの敬体の1行にする任務の判断・単位の境目・命令・進み具合を持つ
- [エディターdef.rsを分ける実装の設計](_doc/設計/エディターdef.rsを分ける実装の設計.md) — issue #677。エディターの型から、タブの求めとエクスプローラーから落としたプレハブを欄を限った借りた組へ移し、50行を超える関数を段階のメソッドに分ける設計。開発用の起動の操作をエディターに残す理由と、受け手ごとの共通の受け口を仕事の候補 1095 に残す理由を持つ
- [種類を見分ける鍵と画面の呼び名を分ける実装の設計](_doc/設計/種類を見分ける鍵と画面の呼び名を分ける実装の設計.md) — issue #669(根5 の直し A)の設計書。ファイルの種類を見分ける鍵と画面に出す呼び名を表と型で分け、画面をシーンの語に揃え、操作の名前からパネルの名前を外す任務の判断・単位の境目・命令・進み具合を持つ
- [開いているファイルが外で動いたときの扱いの実装の設計](_doc/設計/開いているファイルが外で動いたときの扱いの実装の設計.md) — エディターの外でファイルを書き換え・消し・移したときの振る舞いを作る仕事の設計。開いているファイルの今の状態表(世界のファイルの道とパネルのファイルの道)・議題で決めた形・2つの差と作る順と、作る順の2〜5の任務の設計書(保存先の今の様子・外の様子を知る時機・取り消せる読み直しと消えた印・エディターの中の問いの画面・記録)を持つ
- [ネイティブ版のファイルの見せ方とランチャーの直しの実装の設計](_doc/設計/ネイティブ版のファイルの見せ方とランチャーの直しの実装の設計.md) — ネイティブ版エディターのファイルのタブ・題名・「新しく作る」「開く」の入口・エクスプローラー・プロジェクトの木から選ぶファイルを選ぶ画面と、ブリッツランチャーの文字の色・知らせ・消えた行の名前を作る仕事の設計。製品評価4回目の一覧の外の22件の振り分けも持つ
- [エディターの画面の不具合の直しの実装の設計](_doc/設計/エディターの画面の不具合の直しの実装の設計.md) — ネイティブ版エディターの3つの不具合を直す任務の設計:ツールバーのボタンが1文字ずつ縦に折り返る(#619。SengenEgui の折り返す横並びが子を行の残り幅へ押し込まずに次の行へ回すようにする)・ファイルを選ぶ画面とメニューの上にシーンビューの重ねる線が出る(#624)・ファイルのタブの「シーンビューに映っている」印(#556 の残り)
- [撮影の道具の押す位置の合わせ直しの実装の設計](_doc/設計/撮影の道具の押す位置の合わせ直しの実装の設計.md) — 大河 #628 の工程0(仕事の候補 946・996)。撮影の道具を 1536×960 の今の画面に合わせ直し、1操作ずつ受けて撮る口を足し、issue と場面の対応表を作る任務の設計書
- [撮影の道具の押す位置の合わせ直し](_doc/設計/撮影の道具の押す位置の合わせ直し/名前の一覧.md) — 上の設計書の単位N が作った名前の一覧と、単位E1 が作った issue と場面の対応表(`issueと場面の対応表.md`)。夜の単位が使う
- [世界のファイルをほかの種類と対等なファイルにする実装の設計](_doc/設計/世界のファイルをほかの種類と対等なファイルにする実装の設計.md) — ネイティブ版エディターの世界のファイルを、層3 の種類の登録簿の1つの種類にし、開いているファイルの管理が持つようにする仕事の設計。開く・保存・置き換え・編集中のタブ・タブ・自動保存・新しく作る/開くの種類を、ほかの種類と同じ通り道にする(大河 issue #628 の工程2(a))
- [レンダラーとアプリのウインドウのAPI](_doc/設計/レンダラーとアプリのウインドウのAPI.md) — レンダラー(`blitz_render`)とアプリのウインドウ(`blitz_display`)を使うゲームとエディターのコードから見た振る舞いの約束(インターフェースの文書。オーナーが承認した未実装の仕様)。資源の持ち主の3分割(レンダラー・ウインドウの描画先・視点ごとの描画資源)・視点ごとのカメラ相対の基準原点・映し方と描き方の組み合わせ・保証・アプリのウインドウの作り・3Dを描き直す出来事の表・性能の要求6つを定める。コードと食い違ったらコードを直す
- [映し方と描き方の実装の設計](_doc/設計/映し方と描き方の実装の設計.md) — シーンビューの映し方(透視投影・平行投影)と描き方(完全・簡単)を実装するときの、持ち主・単位の境目の契約・単位の分け方・単位ごとの完了の条件と、進み具合の記録。単位ごとの兵士の命令は [命令](_doc/設計/映し方と描き方の実装の設計/命令/) に置く
- [パネルの層の分解の実装の設計](_doc/設計/パネルの層の分解の実装の設計.md) — エディターのパネルの層(パネルの集まり・入力を受けるパネルの組)を分けるときの、持ち主・単位の境目の契約(操作中のパネルの求め方・並べ方と画面だけで行える操作を層4に置くこと)・不変条件・単位の分け方・単位ごとの命令と、後の任務が読む共有する設計
- [エディターの作り直しの実装の設計](_doc/設計/エディターの作り直しの実装の設計.md) — エディターの層6のコンポジションルート `エディター` を作り直す2つの任務(2a: 画面から求めた操作の振り分けを1か所に集める。2b は、目録の持ち主をパネルへ届ける値の持ち主へ移し、受け手の結果の形をそろえ、編集中のタブの証明の値を入れる PR1 と、`try_開く` のうち設定の読み込みとお知らせとツールバーの部分を `起動のときの設定` へ移す PR2 である。開発用の起動と閉じる手順は移さない)の設計書。#381 の時間軸の時計の持ち主も決める
- [複数のウインドウの実装の設計](_doc/設計/複数のウインドウの実装の設計.md) — エディターのパネルを別の OS のウインドウへ出す機能について、レンダラーとアプリのウインドウの API の「保証すること」「アプリのウインドウ」と説明書の2.6・2.8・2.9・2.10の項目ごとに今のコードの配置場所を対応付け、足りないもの(ビューポートの識別子を並べ方のウインドウの番号から求めること・閉じたパネルの開き直しの規則・並べ方の操作の失敗を返す口・カーソルがウインドウの外へ出たこと・アプリのウインドウのテスト・シーンビューを置いたウインドウの通しの自動テスト)を作るときの持ち主と単位の境目の契約と、実装員へ渡す6つの単位の分け方と完了の条件と、見込む変更9への答えを定める
- [UIだけを描くウインドウの実装の設計](_doc/設計/UIだけを描くウインドウの実装の設計.md) — ブリッツランチャーの描画の構成(候補132)を直す任務の、表示の生成条件の置き場と範囲の境目
- [エディターの操作の入口の実装の設計](_doc/設計/エディターの操作の入口の実装の設計.md) — 承認済みの `エディターの起動とメニューの設計.md` の実装の任務Aとして、操作登録表(層4の操作の一覧)へ保存キー・区分「再生」・ファイルの種類つきの新しく作る/開く・押せない理由を足し、ツールバーの構成(置くボタンとその順)を別のファイルへ版1で保存する口を作るときの、持ち主と境目の契約と、後続の任務B・C・Dへの呼び出しの経路を定める
- [ボタンの上のカーソルの実装の設計](_doc/設計/ボタンの上のカーソルの実装の設計.md) — エディターのボタンの上で手のひらの形のカーソルを出す作り(候補139)。SengenEguiの設定項目を足す形と、補いを消す判断
- [外したウインドウの残りの直しの実装の設計](_doc/設計/外したウインドウの残りの直しの実装の設計.md) — 外したパネルのウインドウの残りの直し(候補175〜179)の任務の、持ち主・SengenEgui と blitz_editor と blitz_display の境目の契約・単位の分け方・進み具合
- [配置情報とエディターの道具の実装の設計](_doc/設計/配置情報とエディターの道具の実装の設計.md) — 配置情報の最小契約と、エディターの一覧・選択・インスペクター・ギズモを作る任務の、単位の分け方・単位の境目の契約(最小契約と回転と大きさの型・`配置情報格納先`・種類の一覧のマクロ・`配置情報の表示`・選択を持つ場所)・単位ごとの完了の条件と命令・進み具合を定める。規則の正本は `_doc/設計/ネイティブ版エディター基盤.md` の節「配置情報の約束」である
- [エディターの配置の整理とタブの追加の実装の設計](_doc/設計/エディターの配置の整理とタブの追加の実装の設計.md) — ネイティブ版エディターの画面を、骨組みのパネル(配置情報の一覧・シーンビュー・インスペクター)と道具のパネル(棚・道具の設定・見下ろし図)に分けて並べ直し、パネルのタブを足す入口を作り、シーンビューの回転の軸のずれを直す任務の、配置の案・単位の境目の契約・単位の分け方と命令・進み具合を定める。規則の正本は `_doc/設計/ネイティブ版エディター基盤.md` の節「画面の構成の約束」である
- [ゲームの実行の形の作り直しの実装の設計](_doc/設計/ゲームの実行の形の作り直しの実装の設計.md) — ゲームをトレイト`ゲームの規則`の実装へ移して世界実行を型の引数で持つ作り直しと、個体群の基盤から、型の違う格納先を1つにまとめて持つ仕組みをやめる作り直しの、境目の契約と単位ごとの命令と進み具合
- [世界実行のクレートの切り出しの実装の設計](_doc/設計/世界実行のクレートの切り出しの実装の設計.md) — `blitz_app` から、ゲームの世界を作って固定刻みで進め描画への供給を答える部分を、winit のウインドウを知らない世界実行のクレート `blitz_world_execution` と、2つのゲームの規則の実装のクレート `blitz_game_rules` へ切り出す任務(試遊の準備)の設計。持ち主と依存の向き・`blitz_app` の型を外す差し替え・公開の面・配置場所の対応・単位の分け方を定める
- [個体群の基盤の整理とリネームの実装の設計](_doc/設計/個体群の基盤の整理とリネームの実装の設計.md) — クレート`blitz_ecs`のファイルを本体・デバッグツール・テストツールへ分け直す作業と、その後の名前の直しの、単位の境目と単位ごとの命令と進み具合
- [テストの規則と検査の実装の設計](_doc/設計/テストの規則と検査の実装の設計.md) — 規約の検査器と、実装と検収の規則(スキル・サブエージェントの定義・`.claude/規約/`)を、`.claude/規約/テストの方針.md` の「テストの方針」に合わせる任務の設計と進み具合
- [xtaskの検査器と道具の細かい仕様](_doc/設計/xtaskの検査器と道具の細かい仕様.md) — xtask の検査器と道具が守る約束のうち、規約とほかの設計正本に無い細部。xtask の回帰テストが `参照:` で指す
- [カスタムエージェントのモデル選びの研究](_doc/設計/カスタムエージェントのモデル選びの研究.md) — `.claude/agents/` のカスタムエージェントごとのモデルと effort を、測った結果から決めるための研究の計画(WIP)
- [仮のゲームとエンジンのテストの掃除の実装の設計](_doc/設計/仮のゲームとエンジンのテストの掃除の実装の設計.md) — 仮のゲームとエンジン(描画を除く)のテストを消し、回帰テストを `テストツール/` へ移す任務の設計と進み具合
- [エディターのテストの掃除の実装の設計](_doc/設計/エディターのテストの掃除の実装の設計.md) — エディターの6クレートのテストを、オーナーが選んだ仕様の文の回帰テストだけを残して掃除する任務の設計と進み具合
- [レンダラーのテストの掃除の実装の設計](_doc/設計/レンダラーのテストの掃除の実装の設計.md) — 描画クレート(blitz_render)のテストを、回帰テストフォルダーへ移すか消す任務の設計と進み具合
- [エンジンのAPIの説明書とテストの仕分けの実装の設計](_doc/設計/エンジンのAPIの説明書とテストの仕分けの実装の設計.md) — エンジンのクレートごとに短い API の説明書を作り、`テストツール/` の外に残ったテストを説明書の文に対応する回帰テストだけへ仕分ける任務の設計と進み具合
- [残りのクレートのAPIの説明書とテストの仕分けの実装の設計](_doc/設計/残りのクレートのAPIの説明書とテストの仕分けの実装の設計.md) — PR #250 の仕分けを、エンジンの5つのクレートの外に残るクレートと xtask へ広げる任務の設計と進み具合
- [行数と型の分量の経過観察の実装の設計](_doc/設計/行数と型の分量の経過観察の実装の設計.md) — `cargo xtask conform` の行数と型の分量の検査を、超過を許す台帳と数を合わせる台帳で落とす形から、A〜D の判定と経過観察の形へ替える任務の設計。持ち主・経過観察の記録の原文の形・記録の状態・注意して見るものの出力・単位を定める
- [エディターと経過観察の残りの直しの実装の設計](_doc/設計/エディターと経過観察の残りの直しの実装の設計.md) — PR #287 の中で、仕事の候補の一覧の 55〜59・61・62・64〜66(経過観察の注意の型と記録の読み方と名前、エディターの描画の中の知らせ・ファイルの選び方の持ち主・描画の途中の値・「道を引く」の名前)を直す任務の設計。持ち主と境目・単位・命令を定める
- [blitz_mathのAPI](_doc/設計/エンジンのAPI/blitz_mathのAPI.md) — 数学のクレート `blitz_math` を使うクレートから見た、公開の API の振る舞いの約束(インターフェースの文書。今のコードの写しの草案で、オーナー未承認)。単位の量・座標系と位置と方向・回転と変換・描画へ渡す境界・決定的な値・パーセンタイル値を定める
- [blitz_collisionのAPI](_doc/設計/エンジンのAPI/blitz_collisionのAPI.md) — 衝突数学のクレート `blitz_collision` を使うクレートから見た、公開の API の振る舞いの約束(インターフェースの文書。今のコードの写しの草案で、オーナー未承認)。形の作り方と拒む入力・線分と掃引の問い合わせの答え・高さ場・三角形網・接触点集合・動く形の空間索引を定め、クレートの外から呼ばれていない入口を明記する
- [blitz_simのAPI_剛体](_doc/設計/エンジンのAPI/blitz_simのAPI_剛体.md) — 物理のクレート `blitz_sim` のうち剛体の部分を使う側から見た、公開の API の振る舞いの約束(インターフェースの文書。今のコードをそのまま書いた草案で、オーナー未承認)。外から呼ばれる介入のバイト列を定め、外から呼ばれていない剛体の台帳・接触の工程・関節は約束しない入口として並べる
- [blitz_simのAPI_XPBDと布](_doc/設計/エンジンのAPI/blitz_simのAPI_XPBDと布.md) — `blitz_sim` のうち XPBD の共通の部分・布・拘束グラフ・GPU へ渡すレイアウトを使う側から見た、公開の API の振る舞いの約束(インターフェースの文書。草案で、オーナー未承認)
- [blitz_engineのAPI_描画の準備](_doc/設計/エンジンのAPI/blitz_engineのAPI_描画の準備.md) — エンジンのクレート `blitz_engine` のうち、カメラ・時刻・空と太陽・ライティング・可視判定・アニメーション・自動露出・時間再構成など描画の入力を作る部分の、公開の API の振る舞いの約束(インターフェースの文書。草案で、オーナー未承認)
- [blitz_engineのAPI_世界](_doc/設計/エンジンのAPI/blitz_engineのAPI_世界.md) — `blitz_engine` のうち、実行時アセットの形式・チャンクのストリーミング・世界への問い合わせ・静的物理形状・高さ場・詳細段の選択の、公開の API の振る舞いの約束(インターフェースの文書。草案で、オーナー未承認)
- [blitz_asset_compilerのAPI](_doc/設計/エンジンのAPI/blitz_asset_compilerのAPI.md) — アセットコンパイラ `blitz_asset_compiler` を使う xtask とエディターのサーバーから見た、公開の API の振る舞いの約束(インターフェースの文書。草案で、オーナー未承認)。焼く順序と生成台帳・出力ルートの清掃・壊れたソースの断り方を定める
- [blitz_renderのAPI](_doc/設計/エンジンのAPI/blitz_renderのAPI.md) — 描画のクレート `blitz_render` を使うアプリから見た、公開の API の振る舞いの約束(インターフェースの文書。草案で、オーナー未承認)
- [blitz_assemblyのAPI](_doc/設計/エンジンのAPI/blitz_assemblyのAPI.md) — 部品の組み立てのクレート `blitz_assembly` を使う側から見た、公開の API の振る舞いの約束(インターフェースの文書。草案で、オーナー未承認)
- [blitz_appのAPI](_doc/設計/エンジンのAPI/blitz_appのAPI.md) — アプリのクレート `blitz_app` の起動引数・時間進行・入力の確定・報告など、起動する人と xtask から見た振る舞いの約束(インターフェースの文書。草案で、オーナー未承認)
- [blitz_design_verificationのAPI](_doc/設計/エンジンのAPI/blitz_design_verificationのAPI.md) — 設計の命題と検証のクレート `blitz_design_verification` を使う `cargo xtask design-verify` と blitz_esca のテストから見た、命題の三値の評価・設計関係グラフの構造の検証・宣言からの導出・有限全数の探索・ルールの振る舞いの約束(インターフェースの文書。草案で、オーナー未承認)
- [blitz_appearanceのAPI](_doc/設計/エンジンのAPI/blitz_appearanceのAPI.md) — 見え方の描画入力の組み立てのクレート `blitz_appearance` を使うゲームとエディターから見た、公開の API の振る舞いの約束(インターフェースの文書。草案で、オーナー未承認)。見え方の方式の組・天空の見え方・1描画のセッションの閉じ方と停止する誤り・既定の見え方・視点の履歴を定める
- [blitz_displayのAPI](_doc/設計/エンジンのAPI/blitz_displayのAPI.md) — アプリのウインドウのクレート `blitz_display` を使うゲームとエディターから見た、公開の API の振る舞いの約束(インターフェースの文書。草案で、オーナー未承認)。表示の作り方・出来事と再描画の要求・UI の描画成果と失敗・物理画素への丸めと UI を描いた範囲・メインでないウインドウの開け閉め・埋め込みシェーダーの組み立てを定める
- [blitz_ecsのAPI](_doc/設計/エンジンのAPI/blitz_ecsのAPI.md) — ゲーム世界の個体群の基盤のクレート `blitz_ecs` を使うゲームから見た、公開の API の振る舞いの約束(草案で、オーナー未承認)。実行時個体IDと生存台帳・格納先・問い合わせ・構造変更の予約と反映と取り消し・格納先の組のマクロを定める
- [blitz_fileのAPI](_doc/設計/エンジンのAPI/blitz_fileのAPI.md) — ファイルの読み書きの基盤のクレート `blitz_file` を使う側から見た、公開の API の振る舞いの約束(草案で、オーナー未承認)。名前の検査・パスの木・ルートの作り方・ファイルの開き方・一時ファイル経由の書き込み・ディレクトリの中身のコピーを定める
- [blitz_scene_conversionのAPI](_doc/設計/エンジンのAPI/blitz_scene_conversionのAPI.md) — 描画の形式への変換のクレート `blitz_scene_conversion` を使うゲームとエディターから見た、公開の API の振る舞いの約束(草案で、オーナー未承認)。束の描画入力・基準原点・材質スロット・プリミティブ描画項目の台帳を定める
- [blitz_terrain_bakeのAPI](_doc/設計/エンジンのAPI/blitz_terrain_bakeのAPI.md) — 地形のベイクのクレート `blitz_terrain_bake` を使う資産のコンパイラとエディターから見た、公開の API の振る舞いの約束(草案で、オーナー未承認)。高さ格子と重み格子・詳細段の焼き・焼き直し・地表の高さの問い合わせ・地面の材質を定める
- [blitz_running_worldのAPI](_doc/設計/エンジンのAPI/blitz_running_worldのAPI.md) — 動いている世界のクレート `blitz_running_world` を使うウインドウを持つ側(今は `blitz_app`、試遊ではエディターの再生)から見た、公開の API の振る舞いの約束(公開の型・セッションの外の入口・1描画ごとの借り・終了時の観測)
- [blitz_game_dll_loaderのAPI](_doc/設計/エンジンのAPI/blitz_game_dll_loaderのAPI.md) — 読み込み器 `blitz_game_dll_loader` を使うエディター(任務1b-3の再生の層)から見た、公開メソッド(読み込み・世界実行の生成・panic の本文をコピーして捨てる・外す)・照らし合わせ・DLL を外す順序・後始末の失敗の扱いの約束(草案で、オーナー未承認)
- [blitz_game_hostのAPI](_doc/設計/エンジンのAPI/blitz_game_hostのAPI.md) — ゲームのホストの部品 `blitz_game_host` を使うエディターの再生とゲーム本体から見た、`ビルドの出力のパス` の公開の入口(実行ファイルディレクトリから求める実行時アセットディレクトリなど)の約束(草案で、オーナー未承認)
- [blitz_dev_build_recordのAPI](_doc/設計/エンジンのAPI/blitz_dev_build_recordのAPI.md) — ビルドの記録のクレート `blitz_dev_build_record` を使う `cargo xtask playtest-build` と読み込み器とエディターの再生の層の実装から見た、記録の形・内容の識別値・読み書きと照らし合わせ・材料のソースルートのファイルの読み書きの約束(草案で、オーナー未承認)
- [blitz_engine_sharedのAPI](_doc/設計/エンジンのAPI/blitz_engine_sharedのAPI.md) — 共有DLLのクレート `blitz_engine_shared` が再公開だけを持つこと、ゲームのクレートの依存を含める決まりとその conform の検査、依存してよい側と本番のビルドに入らないことの約束(草案で、オーナー未承認)
- [ゲーム開発用エディター基盤](_doc/設計/ゲーム開発用エディター基盤.md) — ブラウザ版のオープンワールド編集の道具の設計正本(2026-10-04にエディターはRustネイティブへ移すと決定。ブラウザ版は残し、ネイティブ版の設計は `_doc/設計/ネイティブ版エディター基盤.md` が持つ)。GameScriptingTheoryから引き写す層と機械強制(eslint-plugin-boundaries・ts-rs契約鮮度検査)、操作コマンドをブラウザとブラウザなしの適用の2入口から同じTS実装で適用してAIと人の操作の意味を割らない判断、ゲームプロジェクトごとの永続化を差し替える`プロジェクト保管庫`境界、三次元表示の宣言層SengenThree(新設submodule)の方針、エンジンへの明示の書き出し、表示と正本の一致検査、エクスプローラーとファイルタブの画面、型契約の素データ様式、三次元表示は識別色で足りるという原則、建物の外形と焼き上げの契約、建物の格子の正本と保存の検査の11判断を定める
- [見下ろし図による地形編集](_doc/設計/見下ろし図による地形編集.md) — チャンク編集へ、上から見た図の上で等高線を描く方式と粗マスを塗る方式を足す設計正本。正本を高さ格子と材質重み格子のまま残して下書きを併存保存する判断、下書きの編集と生成をすべて編集コマンドの8枝にしてAIと人の操作を割らない判断、等高線からの生成をラプラス方程式の離散解で行い外周を固定する判断、粗マスからの生成を中心の双線形補間で行う判断、逆変換は情報が落ちることを前提にする判断、見下ろし図を中央で三次元と切り替える判断の8件と、正準の通しの自動テスト・操作契約・検収の形を定める(2026-09-03制定)
- [楽曲エディター](_doc/設計/楽曲エディター.md) — ブラウザで動く楽曲の打ち込みの道具を、ゲーム開発用エディターの1つのツールとして立てる設計正本。音をSengenAudio(新設submodule)へ出してWeb Audioの生APIを画面層に出さない判断、演奏の時刻を音声の時計への先読み予約にして画面のタイマーで音を出さない判断、格子のセル・コード進行の参照・打楽器の音をマジック値から判別共用体へ改める3判断、永続化を既存のプロジェクト保管庫へ通して試作の状態ポーリングを移植しない判断、トラックの構成を楽曲データが持つ判断の7件と、層への写像・単位の値オブジェクト・試作からの意図的な改変8件・検収の形を定める
- [クラスタ多光源と点光源の影](_doc/設計/クラスタ多光源と点光源の影.md) — 画面と奥行きを区切った格子のセルごとに、そこへ届く局所光だけを列挙して塗る方式と、点光源に影を持たせる方式を定める着手順5の設計。影響半径を点光源入力の必須フィールドにする根拠・逆二乗へ掛ける減衰の窓・局所光レコードの64バイトへの版上げ・クラスタ格子の形と写像のパラメータ領域・照明束縛レイアウトの枝もパイプラインキーの成分も増やさない判断・公開の入力の局所光源列への置換・布も局所光を消費する判断・点光源の可視性を世界に宣言させGPUの影資源添字を公開しない判断・512かける512かける24層の立方体互換の配列画像1枚を持ち平面へ詰める集約画像を採らない判断・影の減衰を局所光の問い合わせの内側で掛ける判断の15件と、第1段階から第6段階までの段割りおよび検収戦略を定める（**全段階が閉塞済み。検収の入口は`cargo xtask cluster-lights`と`cargo xtask point-light-shadow`であり、第6段階の定点の記録は`_doc/設計/クラスタ多光源と点光源の影.md`「第6段階の定点」が持つ**）
- [大規模世界の生成と遠景](_doc/設計/大規模世界の生成と遠景.md) — 乱数の種から8km×10kmの地形と配置を事前生成し、移動しながら性能を測って容量予算を制定するための設計。検算済みの規模の見積り（8,000チャンク・実行時形式約3.28GiB・先読み半径8の常駐約127MB）と壁4つおよび壁でないもの5件・遠景メッシュを真の面より沈める規則・逆Zと遠クリップ拡大の触点・増分の鍵と生成台帳・カタログ版4の世界の由来など11件の設計判断と、第1段階から第8段階までの段割りおよび検収戦略を定める（**第1段階から第8段階まで完了**。第5段階の遠景は遠景メッシュの描画・空中遠近の奥行き160への拡大・多段シャドウの距離区分の再配分まで、第6段階は岩2種と木2種の散布を版5で閉塞し、第7段階の公式計測がシャドウ2.6ms枠の305.9%超過を確定させて容量の予算を制定した。第8段階の定点の記録は`_doc/設計/大規模世界の生成と遠景.md`「第8段階の定点」にある）
- [部品カタログと接合点](_doc/設計/部品カタログと接合点.md) — 構造物と植物を無数のバリエーションとして作るための設計。バリエーションをメッシュの変形でなく部品の組み合わせで作ることで描画発行数を部品ごとの材質スロット数の総和に留める根拠・接合点をglTFの`extras`へ日本語キーで持つ契約と`export_extras`および`gltf`クレートの`extras`機能という2つの落とし穴の実測・向きに加えて上方向を持たないと姿勢が決まらない理由・接合面の幅と高さがどの軸に対応するかの規約・接合面の寸法を持つことで部品の規格を1つに固定せずに済む理由・接合種別の対応表を網羅的matchで機械強制する設計・展開器を`blitz_assembly`という別クレートへ置いてglTFへの依存をクレート境界で禁じる根拠・部品カタログと展開器の型・実データ7件を直接読んで見つけた契約の穴4件・部品の契約(第3の契約)と接合点の7つの検査項目・段ごとの検収の形・BlenderPythonリポジトリとの契約の接点を定める（**段1から段8まで2026-08-20に実装済みで、既知の不一致は0件である**。組み立ての突き合わせは8組71件が全件一致し、部品は煙突セグメントを加えて17件になった。段6は大規模世界の散布へ部品で組んだ樫の木を足し、版5の検収一式と絵の目視が合格した。段7は親の目視で3点(壁の仕上げ面の向き・骨格と壁の境界の深度の競合・4面の壁の天地)が合格し、段8は骨格の上下積層とベイの継ぎ口と屋根と床と飾りと煙突を収めた(**絵の目視が残る**)。2026-08-22の統合の作戦の段Gで、建物エディターが編集するベイ格子とその組み立て手順への変換が`blitz_assembly`の5つ目の層として加わった）
- [PR #246 の改名の対応表](_doc/設計/PR246の改名の対応表.md) — PR #246 の改名の旧名と新名の対応表。非推奨語の改名と、自動テストを指す語の改名について、識別子・文字列・契約・ファイル名・文書の言い回しの旧名と新名、意味ごとの置き換えの決め方、オーナーの裁定を定める
- [「文書」をファイルへ付け替える設計](_doc/設計/文書をファイルへ付け替える設計.md) — コードの語「文書」を、意味ごとに「ファイル」「設計書」「ドキュメント」「glTF」へ付け替えた対応表。Gemini の判定と、残した「文書」の理由を持つ
- [名前の候補の付け替え(名前2)の設計](_doc/設計/名前の候補の付け替え_名前2の設計.md) — 仕事の候補の行101・102・112の道具とアプリの分の名前とコメントを、Gemini の対案で付け替えた表と、直さなかった行の理由を持つ
- [「帯」の語の付け替え 単位0の設計](_doc/設計/帯の語の付け替え_単位0の設計.md) — コード・画面の文言・設計書の「帯」を意味ごとに普通の日本語へ付け替える前の段の成果。目録・Gemini が決めた新しい名前の表・衝突の検査・「帯が残らない」の検索式・置き換えの任務の割り直し(ネイティブ版の画面・ブラウザ版の画面・地形チャンク・範囲の意味・時間帯の4つ・設計書と語彙)・文字列でつながる約束・語彙の登録の一覧を持つ
- [ファイル形式のバージョンの設計](_doc/設計/ファイル形式のバージョンの設計.md) — エディターが保存するファイルの形式ごとに、リリースバージョンと開発バージョンの組をどう書き、どう確かめるかの実装の形。組の書き方・枠の口・形式ごとの組の書き方と定数の場所を持つ
- [人物定義](_doc/設計/人物定義.md) — 街の人物の1人1ファイルの人物定義の設計正本。人物定義の形・フォルダー・識別子と物語帳の登場人物との関係・失敗の扱い・版・暫定の配置ファイル・実行時の名簿へのベイクの経路・ゲームの側(名簿の受け取り・台帳・箱・高さ・報告)
- [人物定義の書き方](_doc/設計/人物定義の書き方.md) — 手で書く人と AI のための、人物定義と暫定の配置ファイルの書き方の説明書。見本のファイルは同じ名前のフォルダーの下にある
- [進行の定義](_doc/設計/進行の定義.md) — 章と時間帯の名前の一覧(進行の定義)の層・判断・見込む変更。名前の検査・名前から番号を特定する関数・場面の判定・台詞の識別子の置き場を定める
- [進行の定義の書き方](_doc/設計/進行の定義の書き方.md) — 進行の定義のファイルの置き場と書き方の説明書(草案)
- [進行の定義の実装の設計](_doc/設計/進行の定義の実装の設計.md) — #508(工程3-1)の任務の設計書。持ち主と依存の向き・境目の契約・単位の分け方と命令・検査の計画・進み具合
- [文字だけの試遊の道具の実装の設計](_doc/設計/文字だけの試遊の道具の実装の設計.md) — #510(工程3-1b)の任務の設計書。試遊の道具の持ち主・境目の契約・単位の分け方と命令・検査の計画・試遊の進め方・進み具合
- [会話の台本の実行時の形とベイクの実装の設計](_doc/設計/会話の台本の実行時の形とベイクの実装の設計.md) — #513(工程3-2)の任務の設計書。台本の実行時の形とベイク・世界実行とゲームの規則の契約・町の会話・単位の分け方と命令・一致の確かめ・進み具合
- [会話の画面と再生中の会話の反映の実装の設計](_doc/設計/会話の画面と再生中の会話の反映の実装の設計.md) — #515(工程3-3)の任務の設計書。会話の画面の3枚の板と板の語彙・案内と決定が同じ相手を読むこと・反映の観測の台本の反映とログの形・679 の改名・単位の分け方と命令・進み具合
- [音の世界と声の再生](_doc/設計/音の世界と声の再生.md) — 音の世界(専用の World)と声の再生の設計正本。音のクレートの2つの層・声の素材の置き場とベイク・声の再生の指示を状態で運ぶこと・声の出口での指示の反映・音を出すスレッドの決まり
- [声の再生の最小の通しの実装の設計](_doc/設計/声の再生の最小の通しの実装の設計.md) — #517(工程5 の最初の子)の任務の設計書。音の世界の新設と、会話の行を開くと声が鳴る最小の通しの単位の分け方と命令・工程5 の残りの子の案・進み具合
- [ワークフローの最適化の実装の設計](_doc/設計/ワークフローの最適化の実装の設計.md) — 健康診断とビルドの時間を全部測って最適化する仕事の設計書。済んだこと・終わっていない仕事の表・並べて進めている任務の作戦と参謀長の反論の写し
- [声を作る道具の実装の設計](_doc/設計/声を作る道具の実装の設計.md) — #522(工程5 の 5-1)の任務の設計書。声を作る道具と声の指定の表の判断・持ち主・境目の契約・単位の分け方と命令・検査の計画・進み具合
- [再生中の声の差し替えの実装の設計](_doc/設計/再生中の声の差し替えの実装の設計.md) — #523(工程5 5-2)の任務の設計書。再生中に `声/` を見張り、変わった声だけを読んでベイクし、変わらない声を前回のベイクから持ち越す仕組みの持ち主・境目の契約・単位の分け方と命令・進み具合
- [人物定義の形式とベイクの実装の設計](_doc/設計/人物定義の形式とベイクの実装の設計.md) — 大河 #496 の工程1(#497)の任務1の設計書。単位の境目の契約(実行時の形の型)と判断の表と単位ごとの命令を持つ。判断の詳しい理由・比べた案・参謀部の中の反論は [経緯](_doc/設計/人物定義の形式とベイクの実装の設計の経緯.md) にある
- [人物定義の編集のブラウザのページの実装の設計](_doc/設計/人物定義の編集のブラウザのページの実装の設計.md) — 任務 A2(人物定義の編集の道具のブラウザのページ)の設計書。命令が決めたこと・単位の分け方と命令・検査
- [人物をゲームに出す実装の設計](_doc/設計/人物をゲームに出す実装の設計.md) — 大河 #496 の工程1(#497)の任務2の設計書。ゲームが名簿を受け取り、人物を名前付きの個体として台帳に載せ、箱で描き、地面の高さに置き、エディターの再生で通すまでの、単位の境目の契約(世界実行の入口とゲームの規則に足す口・人物の箱の描画束・再生の層)と判断の表と単位ごとの命令を持つ。判断の詳しい理由・比べた案・参謀部の中の反論は [経緯](_doc/設計/人物をゲームに出す実装の設計の経緯.md) にある
- [名簿の差し替えの実装の設計](_doc/設計/名簿の差し替えの実装の設計.md) — 大河 #496 の工程2(#500)の任務1の設計書。世界実行とゲームの名簿の差し替えの2段の口(準備と確定)・ゲームのエンティティIDの対応表・台帳の載せ直しの、単位の境目の契約と判断の表と単位ごとの命令を持つ
- [名簿の反映と公開完了印の実装の設計](_doc/設計/名簿の反映と公開完了印の実装の設計.md) — #500 任務2。動いている世界が出力先から公開済みの世界の組を読んで反映する口(名簿の読み直しと人物の箱の付け替え)と、生成台帳の公開完了印が人物の変化で変わる作りの設計
- [エディターの再生中の人物の反映の実装の設計](_doc/設計/エディターの再生中の人物の反映の実装の設計.md) — #500 任務3。再生中に人物のフォルダーの書き換えを見張ってベイクし直し、動いている世界へ反映するエディターの仕組みの実装の設計
- [反映で変わっていない地形を飛ばす実装の設計](_doc/設計/反映で変わっていない地形を飛ばす実装の設計.md) — #500 任務4。生成台帳を世界に1つ置くアセットの行とそれ以外に分けた内訳で比べ、人物だけの公開でチャンク・地表の層のタイル・高さ場の反映を飛ばす実装の設計
- [保存の形のバージョンの組への移し替えの実装の設計](_doc/設計/保存の形のバージョンの組への移し替えの実装の設計.md) — 保存するファイルの形式の「版」を、リリースバージョンと開発バージョンの組へ移す変更(仕事の候補187)の実装の設計。層3の枠の型と共有の型の付け替え、各形式の組の書き方、古い移行と版1の型を消す単位の分け方と完了の条件と進み具合を持つ。決まりの正本は規約 `.claude/規約/保存の形のバージョン.md`、枠の口と形式ごとの表の正本は「ファイル形式のバージョンの設計」にある
- [設定の書き戻しと版の後始末の実装の設計](_doc/設計/設定の書き戻しと版の後始末の実装の設計.md) — 設定の書き戻しと版の後始末(候補128〜131)を直す任務の、変える形・単位の分け方・禁止事項
- [ブリッツランチャーの設計](_doc/設計/ブリッツランチャーの設計.md) — エディターを起動する前にプロジェクトフォルダーを選ぶ画面(ブリッツランチャー。Unity Hub に当たる)の振る舞いの設計正本。役目・作らないもの・プロジェクトの見分け方・エディターとの関係・画面・保存するものを持つ
- [ブリッツランチャーの実装の設計](_doc/設計/ブリッツランチャーの実装の設計.md) — ブリッツランチャーを実装するときの、単位の境目の契約・持ち主・単位の分け方・進み具合
- [起動と複数プロジェクトの実装の設計](_doc/設計/起動と複数プロジェクトの実装の設計.md) — ネイティブ版エディターを複数のプロジェクトで同時に使うときの、起動の形(引数なしはランチャー)・プロジェクトの識別子・エディターの連絡先・前に出す頼みの通信・ブラウザの見分け・プロジェクトごとのポートの、単位の境目の契約・持ち主・任務の分け方・進み具合
- [仕事の候補の片付け 第1回 任務X(xtask の判定と走査)の設計書](_doc/設計/仕事の候補の片付け_第1回_xtaskの判定と走査.md) — 候補3・4・67・91・92・93・99 の持ち主と単位の分け方と兵士の命令
- [仕事の候補の片付け 第1回 任務A(blitz_app の起動設定と smoke)の設計書](_doc/設計/仕事の候補の片付け_第1回_A.md) — 候補14・73・74・75・174 の持ち主と単位の分け方
- [仕事の候補の片付け 第1回 任務R1a(フレーム同期のスロットの形)](_doc/設計/仕事の候補の片付け_第1回_R1a.md) — フェンスを待ち終えた証しをスロットの資源の組が持ち、送信の口で使い切る形と、R1b へ渡す書き込み口の契約
- [仕事の候補の片付け 第1回 任務M1(数学の値の型と接合)](_doc/設計/仕事の候補の片付け_第1回_M1.md) — 候補87・166・167・214 の持ち主・契約・単位の分け方
- [仕事の候補の片付け 第1回 任務R1b の設計](_doc/設計/仕事の候補の片付け_第1回_R1b.md) — フレームスロットごとの書き込み口が、フェンスを待ったことの証しを受け取るようにした形と、1フレームの描画の流れの変え方
- [仕事の候補の片付け 第1回 任務M2 の設計](_doc/設計/仕事の候補の片付け_第1回_M2.md) — 候補170〜173 の直し
- [仕事の候補の片付け 第2回 任務R2a の設計書](_doc/設計/仕事の候補の片付け_第2回_R2a.md) — 候補105・106・107と109のうちUIだけの描画の側の直しの持ち主と単位の分け方と兵士の命令
- [仕事の候補の片付け 第2回 任務R2b の設計書](_doc/設計/仕事の候補の片付け_第2回_R2b.md) — 候補89・90・110・86と109のうち布の側(blitz_render の誤りの型・布素材の材料・設計解釈マーカー・縦横比の値の型・布の区間の共有)の境目の契約と単位の分け方と兵士の命令
- [仕事の候補の片付け 第2回 任務E1 の設計書](_doc/設計/仕事の候補の片付け_第2回_E1.md) — 候補39・40・41・43・50・52を直すか直さないかを決めた理由付きの判断と持ち場
- [仕事の候補の片付け 第2回 任務C の設計書](_doc/設計/仕事の候補の片付け_第2回_C.md) — 候補150・151・152・206・94・95の持ち主と境目の契約と禁止事項
- [仕事の候補の片付け 第2回 任務S の設計書](_doc/設計/仕事の候補の片付け_第2回_S.md) — 候補200・220・202・231・32・45・146の持ち主と共有の場所と単位の分け方
- [仕事の候補の片付け 第2回 任務M3 の設計書](_doc/設計/仕事の候補の片付け_第2回_M3.md) — 候補222・226・227・229(xtask のテストの範囲の求め方・blitz_sim の姿勢の検査と空間の付け替え・メッシュ頂点属性の非有限の検査)の持ち主と直し方
- [仕事の候補の片付け 第3回 任務GA の設計書](_doc/設計/仕事の候補の片付け_第3回_GA.md) — 候補246・223・224・212・213(GPUの装置のメモリの性質の持ち主・ウインドウなしの環境で得るフェンスの証し・書き込み口の allocator への集約・重ね描きの出どころの確認と破棄待ちの持ち主)の境目と単位の分け方
- [仕事の候補の片付け 第3回 任務E2 の設計書](_doc/設計/仕事の候補の片付け_第3回_E2.md) — 候補71・254・46・218・235(描画1回の流れを、要るフィールドだけを借りる型へ移し、描く種類で関数を分ける)の設計と、操作を当てる処理をエディターに残した理由
- [仕事の候補の片付け 第3回 任務F2 の設計書](_doc/設計/仕事の候補の片付け_第3回_F2.md) — 候補210・211・143・153・208・216(連絡先と設定の保存の形・起動のときのお知らせ・壊れた設定ファイルの退避・層5の映しているファイル)の持ち主と境目と単位。186 はこの回から外した
- [仕事の候補の片付け 第3回 任務H の設計書](_doc/設計/仕事の候補の片付け_第3回_H.md) — 重ね描きの層を cargo の feature の後ろへ置く境目の契約(加法の規則)と単位の命令(候補209)
- [名前の付け替え 第4回: Hydrogen に直接書き換えさせる実験](_doc/設計/名前の付け替え_第4回_Hydrogenの直接書き換えの実験.md) — Gemini 4 Hydrogen に日本語の名前とコメントを直接書き換えさせた実験のやり方・結果・オーナーの判断
- [実機の確認の作戦の案](_doc/設計/実機の確認/作戦の案.md) — `_doc/計画/実機で確かめること.md` の項目を、デスクトップを操作できるセッションのエージェントに確かめさせる作戦と、その前提(ロックの解けた PC・コンピューター操作の道具)
- [実機の確認のエージェントへの命令](_doc/設計/実機の確認/エージェントへの命令.md) — 実機の確認を受け持つセッションが、まとまりごとに確認のエージェントへ渡す命令のひな形
- [実機の確認のバグの修正の実装の設計](_doc/設計/実機の確認のバグの修正の実装の設計.md) — 実機の確認で見つかり仕事の候補の一覧の 447〜460 に入れた14件のバグを、ファイルの重ならない束に分けて兵士へ直させる作戦
- [画面に描く物の作りへ寄せる作戦の案](_doc/設計/画面に描く物の作りへ寄せる作戦の案.md) — 設計書「画面に描く物の作り」から外れている所(ゲームの開発用の画面・3D のパネルの部品・入力欄の余白・ブラシの輪とギズモの置き方)を直し、UI のカタログの実行ファイルを作る作戦。参謀長の反論(`_doc/設計/画面に描く物の作りへ寄せる作戦の参謀長の反論.md`)を同じフォルダーに置く
- [画面に描く物の作り](_doc/設計/画面に描く物の作り.md) — エディターの画面に描く物を、部品・装飾・編集の目印の3種類に分け、部品は SengenEgui だけで組み、プログラムで作るデザインアセットは入力・形・見た目の値・図形にする・画面へ渡すの5つの工程で揃え、エディターを作るための道具は本番に入れない、という作りの考え方
- [ミュシャ風のデザインの設定の実装の設計](_doc/設計/ミュシャ風のデザインの設定の実装の設計.md) — ミュシャ風のデザインのボタンの文字と二重線が重ならないように、二重線を描く描き手が部品の内余白を答える形にし、ボタンの形の値(膨らみ・二重線の間隔・外の余白)を利用者がエディターの設定で変えられるようにする作戦。参謀長の反論(`_doc/設計/ミュシャ風のデザインの設定の参謀長の反論.md`)を同じフォルダーに置く
- [本番と開発の実行ファイルの分け方の実装の設計](_doc/設計/本番と開発の実行ファイルの分け方の実装の設計.md) — ゲームの起動の実行ファイル `crates/blitz_app` から開発用の画面2つを外し、本体に依存する開発用の実行ファイル `crates/blitz_app_dev` にだけ入れる任務 A の設計。依存は開発用から本体への1方向にし、feature で囲まない
- [エディターの開発用の実行ファイルの実装の設計](_doc/設計/エディターの開発用の実行ファイルの実装の設計.md) — エディター自体を確かめる機能(シーンビュー4つの GPU 時間の計測と画面の自動テスト)を本体 `blitz_editor` から外し、本体に依存する開発用の実行ファイル `blitz_editor_dev` に置く仕事の設計。丙1 は本体の入口を作り、GPU 時間の計測を移す
- [開発用の起動の時点の形の実装の設計](_doc/設計/開発用の起動の時点の形の実装の設計.md) — 本体の入口のトレイト `開発用の起動` を描画1回の中の時点ごとにメソッド1つにし、`エディターの動作Kind` は開発用の起動を貸すだけにする設計(第4の作戦 甲1)
- [エディターの起動の入口の終わり方の実装の設計](_doc/設計/エディターの起動の入口の終わり方の実装の設計.md) — 本番の入口と開発用の起動の入口が共有した終わり方の型を、入口ごとの型(イベントループの受け手とエディターのウインドウの型の引数)で分け、互いに届かない選択肢を `unreachable!` で守る形を無くした設計(第4の作戦の任務 甲2)
- [エディターの入口と開発用の側の値の型の実装の設計](_doc/設計/エディターの入口と開発用の側の値の型の実装の設計.md) — エディターの入口と開発用の実行ファイルの境目に残った裸の数とタプルを名前の付いた値の型にし、開発用の側が入口の値を写し直していた観測の型4つを消して、判定の側を入口の型へ付け替える設計(第4の作戦の任務 甲3)
- [エディターの外に残る開発用の口と起動の語の実装の設計](_doc/設計/エディターの外に残る開発用の口と起動の語の実装の設計.md) — 任務 丙。エディターの外のクレートに残る開発用の起動の口を、移すか残すかに決めて直し、開発用の実行ファイルの起動の語を列挙にする
- [画面の自動テストの移植の本体の側の実装の設計](_doc/設計/画面の自動テストの移植の本体の側の実装の設計.md) — 画面の自動テストを開発用の実行ファイルへ移す仕事の、本体の側の入口(起動の入口)の契約を決める設計
- [画面の自動テストの移植の開発用の側の実装の設計](_doc/設計/画面の自動テストの移植の開発用の側の実装の設計.md) — 画面の自動テストを開発用の実行ファイルへ移す仕事の、開発用の側の契約・移植・根の組み立てを受け持つ任務の設計
- [UIのカタログの実装の設計](_doc/設計/UIのカタログの実装の設計.md) — SengenEgui の部品の種類と状態を、エディターのデザイン(標準とミュシャ風)で描き、デザインを切り替えて1つずつ見せる、エディターとは別の実行ファイル `crates/blitz_editor_ui_catalog` の最初の形。`cargo xtask ui-catalog` で起こし、インストーラーに入れない
- [カタログの口の実装の設計](_doc/設計/カタログの口の実装の設計.md) — 第3の作戦の任務 甲(カタログの口)の作業の設計。任務の単位の境目・命令・進み具合を持ち、任務が終わったらカタログの作りで変わった判断を正本へ移す
- [カタログの書き出しと測る条件と並びの実装の設計](_doc/設計/カタログの書き出しと測る条件と並びの実装の設計.md) — 第3の作戦の任務 乙(カタログの書き出しと測る条件と並び)の作業の設計。任務が終わったらカタログの作りで変わった判断を正本へ移す
- [3Dのパネルの部品と入力欄の内余白の実装の設計](_doc/設計/3Dのパネルの部品と入力欄の内余白の実装の設計.md) — シーンビュー・見下ろし図・ゲームビューの中の部品にも、寸法を小さくしたミュシャ風の部品の描き手を当て、入力欄の文字周りの内余白を二重線の描き手が答える形にする、作戦の任務 B の設計
- [GPU資源の確保係と位相つきのメッシュの分解の実装の設計](_doc/設計/GPU資源の確保係と位相つきのメッシュの分解の実装の設計.md) — 型の分解 その1(仕事の候補 413・302)の作業の設計。資源型の組み立てを資源型へ返して確保係を Vulkan の物を作るメソッドだけにする判断と、メッシュの面の角Listの切り出しと、位相つきのメッシュに残る D を外す作り直しの方向を持つ。任務の単位の境目・命令・進み具合を持つ
- [画面の部品の体系の実装の設計](_doc/設計/画面の部品の体系の実装の設計.md) — 子 issue #656 の任務。意味を持つ記号(Lucide の SVG と意味の名前)・値の欄(名前と値の1行・3軸・色・折り畳める見出しの行)・役割の記号のボタンを作り、UI のカタログに並べる
- [字の記号を記号へ置き換えキーをUnityに合わせる実装の設計](_doc/設計/字の記号を記号へ置き換えキーをUnityに合わせる実装の設計.md) — issue #659 と仕事の候補 1096 の任務の設計書。ツールバー・タブ・木の行の字の記号を記号へ置き換え、ギズモのキーを W・E・R に、右ボタンを Unity の見回しに替える。持ち主・境目の契約・単位と命令・見積もり・進み具合を持つ
- [1つの部品の不具合7件の実装の設計](_doc/設計/1つの部品の不具合7件の実装の設計.md) — 仕事の候補 1097 の任務の設計書。一行テキスト入力の焦点・軸と方角の語・形の編集の相手の見出し・字の記号の説明・木の行の名前を F2 で変えることを直す。持ち主・境目の契約・単位と命令・見積もり・進み具合を持つ
- [ドロップの置き方をUnityに合わせる実装の設計](_doc/設計/ドロップの置き方をUnityに合わせる実装の設計.md) — 仕事の候補 1065 の任務の設計書。構造のパネルの行の上へのドロップを子にすること・シーンビューの置く位置の予告・光線が地面に当たらないときの置き方を Unity に合わせる。持ち主・境目の契約・単位と命令・見積もり・進み具合を持つ
- [置いた建物と動物を部品のモデルで描く実装の設計](_doc/設計/置いた建物と動物を部品のモデルで描く実装の設計.md) — issue #688(仕事の候補 1098)の任務の設計書。見た目のプレハブと組んだ見た目の書き出し、区画から合成して世界の木の表示で描く。持ち主・境目の契約・単位と命令・見積もり・進み具合を持つ
- [世界の木の実装の設計](_doc/設計/世界の木の実装の設計.md) — 子 issue #660 の任務。パーツとゲームの物の木の第9段階の任務3・4(世界の木のコアと保存・世界の木の画面)と、世界とプレハブの物の一覧とインスペクターを1組にすること
- [画面の並べ方を作業に合わせる実装の設計](_doc/設計/画面の並べ方を作業に合わせる実装の設計.md) — issue #662 の任務の設計書(作業ごとの画面の並べ方)
- [開いたままの画面のissueの仕分けの実装の設計](_doc/設計/開いたままの画面のissueの仕分けの実装の設計.md) — issue #679 の任務の設計書。開いたままのエディターの画面の issue 31件を、根の直しの後の main と照らして分ける調べものの単位と命令と、撮影の道具で撮らない判断
- [名前の付け替えの残り 作戦の案](_doc/設計/名前の付け替えの残り/作戦の案.md) — 束「C 名前の付け替え」を大佐3人の第1期と大佐1人の第2期で通す作戦(目的・終わりの状態・任務の表・確認の計画)
- [名前の付け替えの残り 任務A1の設計](_doc/設計/名前の付け替えの残り/任務A1の設計.md) — 束「C 名前の付け替え」の任務A1(モデル編集とタイムラインの名前の残り)の、命令が決めたことと行ごとの処置と単位の分け方を定める設計書
- [名前の付け替えの残り 任務A2の設計](_doc/設計/名前の付け替えの残り/任務A2の設計.md) — 束「C 名前の付け替え」の任務A2(エディターの層6と画面)の、行ごとの処置と単位の分け方を定める設計書
- [名前の付け替えの残り 任務Bの設計](_doc/設計/名前の付け替えの残り/任務Bの設計.md) — 束「C 名前の付け替え」の任務B(エンジンの名前の付け替え)の、行ごとの処置と単位の分け方を定める設計書
- [名前の付け替えの残り 任務Cの設計](_doc/設計/名前の付け替えの残り/任務Cの設計.md) — 束「C 名前の付け替え」の任務C(塗る道具の筆をブラシへ、一筆と筆跡をストロークへ、GPU 時間の計測の焼き上げをベイクへ付け替える)の判断・付け替えた名前・単位・進み具合
- [名前の付け替えの残り 任務A1の兵士への命令](_doc/設計/名前の付け替えの残り/任務A1の兵士への命令.md) — 大佐 A1 が任務A1 のリネーム員へ出す命令。共通の部分と、各単位の部分を持つ
- [名前の付け替えの残り 第2回 作戦の案](_doc/設計/名前の付け替えの残り_第2回/作戦の案.md) — 名前の付け替えの残り 第2回の作戦の案
- [ミュシャ風の装飾 作戦の案](_doc/設計/ミュシャ風の装飾/作戦の案.md) — Google ドライブで作ったミュシャ風の装飾(植物の成長のアニメーションと、二重線の枠・タブ・部品の輪郭)をネイティブのエディターへ載せる作戦の案。任務 A(装飾の核)・B(SengenEgui の描き手の API)・C(エディターへ載せる)の契約・大きさ・確認の計画を持つ。参謀長の反論と採否(`参謀長の反論.md`)を同じフォルダーに置く
- [ミュシャ風の装飾 任務Aの設計](_doc/設計/ミュシャ風の装飾/任務Aの設計.md) — 植物の核・器官の絵・飾りの形を、egui を知らない装飾の核のクレートと、egui の図形へ変えるクレートへ移す設計。層と依存の向き・描く操作の列の契約・揺れを変形だけで足す形・単位の分け方と進み具合・C が使う入口を持つ
- [ミュシャ風の装飾 任務Bの設計](_doc/設計/ミュシャ風の装飾/任務Bの設計.md) — SengenEgui に枠の描き手と部品の描き手を足す任務の、境目の契約・単位・命令
- [ミュシャ風の装飾 任務Cの設計](_doc/設計/ミュシャ風の装飾/任務Cの設計.md) — 装飾の核と SengenEgui の描き手をエディターへつなぐ設計。装飾の持ち主・枠と部品の描き手・植物を置く場面・成長の時計と揺れの切り替えと再描画の要求・紙とインクのテーマ
- [名前の付け替えの残り 第2回 任務Dの設計](_doc/設計/名前の付け替えの残り_第2回/任務Dの設計.md) — 任務D の設計。行232・428・429・430・432 の処置と付け替えた名前
- [名前の付け替えの残り 第3回の設計](_doc/設計/名前の付け替えの残り_第3回/設計.md) — 第3回の設計。行232・417・428・430・431・432・445・461・462・475・478・491 の処置・単位の範囲・付け替えた名前・進み具合
- [523 の日本語の名前を Gemini に通す任務の設計](_doc/設計/523の日本語の名前をGeminiに通す任務/設計.md) — PR #530 で足したファイルと変えたファイル65件の日本語を Gemini に通す任務の区画・確認・進み具合
- [地形の焼き直しの一次計測](_doc/計測/地形の焼き直しの一次計測_2026-10-07.md) — ネイティブ版エディターで地面1チャンクを描画ごとに焼き直してレンダラーの描画束を差し替える費用(焼く時間・差し替える時間・描画の間隔)と、差し替えを600回続けたときのGPUの専用メモリの推移の追記専用記録
- [地形の頂点の書き換えの計測](_doc/計測/地形の頂点の書き換えの計測_2026-10-07.md) — ネイティブ版エディターの地面を頂点を書き換える描画対象へ移した後の、焼き直しを続けたときのステージング転送の完了待ちと材質の資源表の世代の作り直しの有無と、映す時間の追記専用記録
- [M11計測記録](_doc/計測/M11_2026-07-23.md) — 固定ベンチと長時間実行の追記専用記録
- [OW2計測記録](_doc/計測/OW2_2026-07-25.md) — 固定ベンチ5回反復による33ms級遅延の再現性判定、長時間実行、描画対象数スケーリングの追記専用記録
- [OW2第10段計測記録](_doc/計測/OW2第10段_2026-07-26.md) — 固定経路のチャンク読込・解除順の再現性、30分相当反復のRAM・VRAM推移、ストリーミングがメインスレッドを占める時間の追記専用記録
- [OW3計測記録](_doc/計測/OW3_2026-07-28.md) — 原点移動不変性、異LOD境界の亀裂、複数LODを含む先読み半径2ストリーミングの追記専用記録
- [OW4計測記録](_doc/計測/OW4_2026-07-29.md) — 植生の密度だけを変えた5物量点（10,000〜1,000,000個体）のCPU区間・GPU時間・計数・会計・プロセス実測と、折れ点および支配区間の追記専用記録
- [OW5第8段計測記録](_doc/計測/OW5第8段_2026-08-01.md) — 低い太陽（17時）と本番描画条件で採った空・4距離区分シャドウ・CPUの可視個体の選別・GPU定常合計の予算判定と、4距離区分の世界メートル毎テクセルの追記専用記録
- [シャドウ律速切り分け計測記録](_doc/計測/シャドウ律速切り分け_2026-08-03.md) — シャドウ性能の是正の段S1で採った6軸(キャスター対照・解像度・余白・視点・頂点量・太陽高度)の実測と一次判定、および段S2-1の裁定水準を導くキャスター距離分布の追記専用記録
- [IBL全更新費用計測記録](_doc/計測/IBL全更新費用_2026-08-04.md) — 順3-I完了時点の、時計進行中の間接照明の全更新費用(合成区間の分位)と更新なし定常の追記専用記録
- [順3-II費用計測記録](_doc/計測/順3-II費用_2026-08-06.md) — 順3-II完了時点の、間引き後のIBL更新1回と時間平均・局所可視性補正・自動露出・深度プリパス3条件の公式値、制定した予算、機材の二峰性、無効化した旧値の追記専用記録
- [順2時間再構成費用計測記録](_doc/計測/順2時間再構成費用_2026-08-09.md) — 段4完了時点の、時間再構成パスの3窓の公式値と採用条件、制定した0.45msの枠、由来注記が残らない入口であることの限定、同じ実行の参考値と局所可視性の未解決の観察、実表示ペーシングの観測とその主張範囲の追記専用記録
- [ブロック圧縮の容量効果計測記録](_doc/計測/ブロック圧縮の容量効果_2026-08-09.md) — 着手順4のアセット形式整備の完了時点で採った、対照の板とDamagedHelmetの実行時形式のバイト数の縮小率とその内訳の算術、絵の成分差の統計と度数分布、GPU時間を測らない理由と主張しない範囲の追記専用記録
- [大規模世界第7段階計測記録](_doc/計測/大規模世界第7段階_2026-08-18.md) — 8km×10kmをkm級の固定経路で移動する代表条件で採った3プロセス×3反復=9標本の公式値、シャドウ2.6ms枠の305.9%とGPU定常合計16.6ms枠の133.1%の超過とその帰属、9標本で一致した決定的な値と新設した投入インデックス数の軸、この夜に二峰が現れなかった事実の追記専用記録
- [キャラクターの移動の問い合わせ計測記録](_doc/計測/キャラクターの移動_2026-09-02.md) — 第2段階(段差の持ち上げまで)の完了時点で、場所巡りの台本240刻みをリリース版で3回走らせて採った1刻みの問い合わせ件数の分布と1刻みのCPU時間(平均・p50・p99)、および「世界の形への問い合わせ」の枠を正式化する候補(p50の1.4から1.7倍、または1件あたりの見積もりを最大7件へ伸ばした値の1.4から1.7倍)の追記専用記録
- [XPBDの並列方式の計測記録](_doc/計測/XPBD並列方式_2026-09-02.md) — XPBD共通拘束基盤の実装順2(Issue #35)で、ラグランジュ乗数を拘束ごとに持つGPUの3つの並列方式(固定小数の原子加算・グラフ彩色・二段階)を規則格子と不規則グラフの2種類で同じ条件で走らせ、ラテン方陣の回転3周で採った一刻みのGPU時間・拘束違反・CPUの正典式との差・ビット一致・メモリ・計算の発行数と、反復回数を変えた補助値、由来注記と採用の可否の追記専用記録
- [布のXPBD化の計測記録](_doc/計測/布のXPBD化_2026-09-02.md) — XPBD共通拘束基盤の実装順3(Issue #36)で、布の構造とせん断の距離拘束をグラフ彩色の本来のXPBDへ移した前後の布の1刻みのGPU時間(3実行ずつのパス別p50)、CPUの参照計算との突き合わせ(コンプライアンス0と0.01の位置と乗数の最大差)、反復回数と刻み幅を変えたときの硬さの追記専用記録
- [布の目標拘束の計測記録](_doc/計測/布の目標拘束_2026-09-02.md) — XPBD共通拘束基盤の実装順4(Issue #37)で、布の固定とアタッチと掴みを逆質量の書き換えから目標拘束の着脱へ移した前後の布の1刻みのGPU時間(3実行のパス別p50)と、CPUの参照計算との突き合わせ(位置・距離拘束の乗数・目標拘束の乗数の最大差)の追記専用記録
- [布とロープの曲げ拘束の計測記録](_doc/計測/布の曲げ拘束_2026-09-02.md) — XPBD共通拘束基盤の実装順5(Issue #38)で、線(片持ちのロープ)と面(布)へ曲げ拘束を足したときの曲げのコンプライアンス別・刻み幅別・反復回数別の垂れと折れ角(CPUの参照計算)、布の1刻みのGPU時間の前後、CPUの参照計算との突き合わせ(位置・曲げ拘束の乗数の最大差)の追記専用記録
- [剛体の姿勢自由度の検証記録](_doc/計測/剛体の姿勢自由度_2026-09-02.md) — 剛体の状態と接触の実装順1(Issue #39)で、姿勢自由度の予測(陰的なジャイロ項)の反証4つの観測値(自由回転の角運動量の比・散逸の減少・中間軸の反転・陽的の発散)、補正の分配の解析解、3つの検証拘束(剛体の目標・接続・ねじり)と剛体と点の距離拘束の収束をCPUの参照計算で採った追記専用記録
- [剛体の接触の摩擦と反発の検証記録](_doc/計測/剛体の接触の摩擦と反発_2026-09-03.md) — 剛体の状態と接触の実装順2(Issue #40)の段2で、判断13の静止摩擦(坂の保持と滑走と等方性と位置化を外した反証)・判断14の速度段階(滑走の減速度・跳ね返りの高さ・静置の非跳躍・動摩擦の上限・低速の抑制)・判断16の接触の履歴の対応付けをCPUの参照計算で採った追記専用記録
- [剛体の接触の静止摩擦の数値契約の診断](_doc/計測/剛体の接触の静止摩擦の数値契約の診断_2026-09-06.md) — Issue #59の第1段階で、静止摩擦の保持と滑走の境界が座標の単精度と解法の許容差にどう依っているかを測った追記専用記録。坂の境界・世界内の平行移動・解法の許容差だけを振る3つの表と、単精度の本番の経路と倍精度の参照計算の差、細分ごとの円錐の比と再構成された速さの振れを持つ
- [剛体の接触の細分数と収束の計測記録](_doc/計測/剛体の接触の細分数と収束_2026-09-05.md) — 剛体の状態と接触の実装順2(Issue #40)の3つ目の作業のPull Request #67で、細分数4・8・16で同じ食い込みを要求する検査を合否から外して計測へ移した裁定を受け、箱10段の塔の501刻みから600刻みの定常の最大の食い込みを細分数4・8・16・32で測った追記専用記録
- [剛体の接触の休止の切り分けの計測記録](_doc/計測/剛体の接触の休止の切り分け_2026-09-05.md) — 剛体の状態と接触の実装順2(Issue #40)の3つ目の作業のPull Request #67で、箱10段の塔が休止しない原因を判断18の静穏の4条件ごとに数え、原因が休止の工程でなく上流の接触点集合の特徴の識別の入れ替わり(Issue #75)であることを切り分けた追記専用記録
- 関連リポジトリ: [GameScriptingTheory](../GameScriptingTheory/README.md)（`C:\devs\GameScriptingTheory`） — ゲームスクリプティング理論（仕様書の正しい媒体は判別共用体を持つ型システムである、とする理論）の検証場。理論書クレートとサンプルゲームを持つ。エンジン非依存であり、本エンジンがその生成物を消費する段になったらサブモジュール化を検討する
- シェーダー言語は Slang を採用済み（M1で導入。SPIR-V/DXIL/Metal 出力可。API より移植性に効くため先に固定。ビルド時は build.rs、実行中はホットリロードが slangc を呼ぶ）
- 当面 Windows + Vulkan のみ。Vulkan 自体がポータブルなため Linux/Android/MoltenVK 展開は後から可能。RHI（マルチAPI抽象層）はコンソール対応が現実になった時点で切り出す
