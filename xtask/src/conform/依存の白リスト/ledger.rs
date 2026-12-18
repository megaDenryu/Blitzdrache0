//! @explain @purpose @contract @see クレートごとに許される依存の白リスト。担当するのは、どのクレートがどの依存を持ってよいかの正本を持つことだけである。
//!
//! 検査の工程から分けているのは、クレートや依存を足すときに触るのがこの表だけであり、工程の側は触らないためである。
//! 触れる対象と変わる理由が別であることが分ける根拠である。
//! このファイルは100行を超えることを、宣言的データリテラルとして経過観察の記録に載せている(`_doc/計画/経過観察の記録.md`)。中身は手続きを持たない3つの定数の宣言だけであり、白リストはクレート1つにつき1つの行を並べた表である。クレートや依存を足すたびに伸び、表を行数で切ると、どのクレートが何を知ってよいかを1か所で見渡せなくなる。
//!
//! 表の行を分断しないため、行末に収まらない採用の経緯はここへ集める。blitz_collision は衝突数学層であり、
//! 世界もチャンクもアセットもGPUも知らない純粋な数学であることを、ドキュメントでなくこの表で守る
//! (参照: `_doc/設計/世界の形と衝突基盤.md`)。blitz_assembly は部品の接合と組み立ての層であり、
//! glTFもファイルシステムも知らない純粋計算である(参照: `_doc/設計/部品カタログと接合点.md`「機械強制の手段」)。
//! blitz_game はゲームロジック層であり、設計正本が許すのは blitz_engine・blitz_math・blitz_design の3つで、blitz_engine は白リストへ
//! 実依存になった時点で足す(参照: `_doc/設計/ゲーム制作アーキテクチャ.md`「10項目の到達点」の1項目めと Issue #137)。winit・egui・ashへは依存させない。
//! blitz_game の blitz_design は、ゲームロジック層の型へ設計解釈マーカーを付けるための依存である(2026-09-25。Issue #137)。
//! blitz_design は依存ゼロの最下層であり、blitz_sim と blitz_esca が既に同じ形で依存しているため、依存木の到達範囲を広げない。
//! xtask の blitz_asset_compiler は配置場所とファイル名の文字列の正本を読むためだけの依存であり、検収がコピーを
//! 持たないための例外である。xtask の blitz_math はパーセンタイル値の求め方の正本を読むための同じ形の例外であり、
//! 検収が測る値と計器が報告する値を同じ式で求めるために足した。コピーを持つと、同じ「95パーセンタイル値」という
//! 名前の数が検収と計器で別の標本を指す(この2つの入口は実際に別の式を持っていた)。
//! crossterm は`cargo xtask menu`の端末の生モード制御専用である。
//! editor_server はゲーム開発用エディターの第1段で新設した、ブラウザからの静的配信と生存確認のエンドポイントを持つ独立サーバーである。
//! 判断5(ソースアセットの書き出し)で blitz_asset_compiler への依存を追加したのは、高さ格子のバイト書式の正本(書き手)を
//! 再利用し、editor_server 側では書式を写さないためである。blitz_engine はその関数(`try_高さ格子を切り出す`)の引数型
//! (チャンク座標)を組み立てるために直接要る。blitz_asset_compiler が既に blitz_engine(→blitz_render→ash)を連鎖依存に
//! 持つため、この2つの追加は依存木の到達範囲を広げない(参照: `_doc/設計/ゲーム開発用エディター基盤.md`「判断5」)。
//! ctrlc は`cargo xtask editor`がCtrl+Cを捕らえて子プロセスの木を終わらせるためだけの依存である。
//! win32job は`cargo xtask editor`自身が強制終了されたときに、起動した子孫をWindowsのジョブオブジェクト(Job Object)で
//! まとめて終わらせるためだけの依存であり、Windows向けのビルドでのみ引く。Ctrl+Cの捕捉が走らない止め方に対する
//! 最後の網であり、ctrlcでは届かない範囲だけを埋める。
//! blitz_ecs はゲーム世界の個体群の基盤であり、thiserror 以外の何も知らない。具体ゲームの型も、物理・描画・アセットの型も
//! 知らないことをこの表が課す。逆向きに blitz_sim・blitz_engine・blitz_render の行へ blitz_ecs を書かないことが、
//! それらが個体群を知らないことの強制である(参照: `_doc/設計/ゲーム世界の個体群の基盤.md`「層の定義」)。
//! blitz_sim → blitz_collision は剛体の接触が接触点集合の型を直接読むための依存であり、剛体力学層を `blitz_sim` へ置く
//! 判断1の機械強制である(参照: `_doc/設計/剛体の状態と接触.md`「判断1」)。blitz_sim は引き続き blitz_engine・
//! blitz_render・blitz_app を知らず、この表がそれを課す。
//! blitz_design は「Rust上の型が設計上何として解釈されるか」を宣言する共通の設計語彙であり、依存ゼロの最下層である。
//! シミュレーションもEsca世界もゲームロジック層も知らないことをこの表が課し、逆向きに blitz_sim と blitz_esca と blitz_game の行へ書くことがその利用を許す。
//! blitz_esca はゲーム『Esca』のロジック層であり、blitz_design・blitz_math・thiserror・graphite 以外を知らない(参照: `_doc/設計/Esca/設計正本.md`)。
//! blitz_esca の graphite は、Escaの地点と経路の表現を、Rustの型で検査される型付きのグラフで書くための依存である(2026-09-26。Issue #187 の作業C)。
//! 許可を先に置き、依存そのものは作業Gで足す。ゲームエンジンの内側の基盤のクレートへは許可しない(Issue #187 のオーナーの裁定)。
//! blitz_design_verification は設計の命題と検証の共通語彙の正本であり、通常依存は blitz_design だけである。ドメインのクレートも xtask も知らない
//! (参照: `_doc/設計/設計オントロジー.md` 第7節から第10節)。**xtask のこのクレートへの依存は、命題と証拠の正本を二重化しないための例外である。**
//! 構造の検証は xtask が抽出したグラフの上で走り、振る舞いの有限全数の検証はドメイン側のテストが実物の状態遷移関数を呼んで走る。
//! 2つが同じ `命題` の型を語らなければ、構造の原子と振る舞いの原子を1つの連言へ結べない。コピーを置くと、この表が別の箇所で禁じている
//! 「正本と写しで同じ値を持つべき定数の一致」の精神に反する二重の台帳になる(2026-09-22。Issue #174 のオーナー裁定)。
//! blitz_shader_spirv はシェーダーをSPIR-Vへコンパイルするビルドスクリプトと、その結果のバイト列だけを持つ。実行時の処理を持たず、
//! 依存も持たない。blitz_render を知らないことをこの表が課す(参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断11」)。
//! blitz_appearance は見え方の描画入力の組み立て(裁定待ちの語)の層であり、エンジンと thiserror だけを知る。ゲームの実行ファイルとエディターの両方が使うため、
//! この行は blitz_app の行に含まれる依存だけを書く(参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断10」「判断13」)。
//! blitz_file は一時ファイル経由の書き込みと一時ファイルの接尾辞の正本であり、何にも依存しない。資産のコンパイラと editor_server と blitz_app と
//! エディター基盤のコアは、書き込みのコピーを持たないために依存する(参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断17」)。
//! xtask の blitz_file は、リポジトリの中の木とコード健康診断の出力先をパスの木で宣言するための依存である(参照: `_doc/設計/パスの宣言.md`)。
//! blitz_editor_core はネイティブ版エディターの層3であり、画面(egui・sengen_egui)も描画(blitz_render・blitz_engine)もゲームドメインも知らない。
//! 保存に一時ファイル経由の書き込みを、型の設計上の役割の宣言に blitz_design を使う(参照: 同「判断3」「判断17」)。
//! blitz_editor_web_core は Web の契約(クレート名は仮の名前)であり、層3と、パスの基盤と、通信の形の serde と serde_json だけを知り、axum・tokio・画面・ゲートウェイを知らない(参照: `_doc/設計/エディターのWeb配信基盤.md`「層と依存の向き」)。
//! blitz_editor_web_core と blitz_spec_editing_web と blitz_story_editing_web と blitz_person_editing_web の ts-rs は、機能 typescript のときだけ、ブラウザが使う TypeScript の型を Rust の型から生成するための依存である(参照: `_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md`「持ち主と依存の向き」)。
//! blitz_editor_gateway は Web ゲートウェイであり、Web の契約と、HTTP の axum と非同期の tokio と、通知を JSON にする serde_json と thiserror と、Web の画面フォルダーのファイルを配る tower-http と、そのフォルダーを絶対パスの型で持つ blitz_file だけを知り、層3・道具・画面・ゲームを知らない(参照: `_doc/設計/エディターのWeb配信基盤.md`「層と依存の向き」「判断1」「判断9」)。
//! blitz_story_editing_core は物語編集の道具のコア(層5のうち画面と Web を持たない側)であり、層3と、保存の形の ron と serde と、失敗の型の thiserror だけを知り、Web の契約と ts-rs を知らない。ron は移植元の保存の形(RON)を変換せずに読み書きするための依存であり、この行にだけ書く(参照: `_doc/設計/エディターのWeb配信基盤の第3段前半の実装の設計.md`「持ち主と依存の向き」)。
//! blitz_story_editing_web は物語編集の道具の通信の変換であり、道具のコアと層3と Web の契約と通信の形の serde と、失敗の型の thiserror だけを知る。保存の形の素データはコアの中に閉じるため、通信の形の素データは別の型にし、コアは Web の契約を知らない(参照: 同「持ち主と依存の向き」「道具の通信の変換と通信の形」)。
//! blitz_spec_editing_core は仕様編集の道具のコア(層5のうち画面と Web を持たない側)であり、層3と、保存の形の serde と serde_json と thiserror だけを知り、Web の契約と ts-rs を知らない。blitz_spec_editing_web は仕様編集の道具の通信の変換であり、道具のコアと層3と Web の契約と通信の形の serde と serde_json だけを知る(参照: `_doc/設計/エディターのWeb配信基盤の第4段の実装の設計.md`「持ち主と依存の向き」)。
//! blitz_form_version_json は保存の形のバージョンの組を JSON で読み書きする規則であり、層3の上に置き、層5の核と層6が使う。blitz_design・blitz_editor_core・serde・serde_json だけを知る。
//! blitz_chunk_editing_core はチャンク編集の道具のコア(層5のうち画面を持たない側)であり、blitz_engine を知らない。blitz_engine は blitz_render に依存するため、
//! チャンク座標を自分の型で持つ。数学の型に blitz_math を使う(blitz_math は glam だけに依存する)。
//! blitz_terrain_bake は地形のベイク(裁定待ちの語)の層であり、blitz_collision・blitz_engine・blitz_math・thiserror だけを知る。アセットコンパイラとエディターが使い、
//! ゲームの実行ファイルは使わないため、共有の層には名指さない(blitz_app の行に blitz_collision が無い。参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断15」)。
//! 共有の層のクレートは、下の `共有の層` の宣言で名指す。名指したクレートの行が blitz_app の行に含まれることは、その宣言が機械で検査する。
//! 共有の層のクレートを足すときは、白リストの行と宣言の一覧の両方へ書く。
//! blitz_display はアプリのウインドウのクレート(裁定待ちの語)であり、アプリのウインドウと埋め込みシェーダーの組み立てとUIの描画の予定の3つの部分木を持つ。エンジン・blitz_design・blitz_shader_spirv・
//! winit・egui・egui-winit・thiserror だけを知り、blitz_appearance・ゲーム・エディター・sengen_egui を知らない(参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断10」「判断16」)。
//! blitz_display の機能 `読み上げ対応` は、egui-winit の機能 `accesskit` を有効にし、accesskit と accesskit_winit を推移的に引き込む。直接の依存は増えないので、この表の行は変わらない。エディターだけが機能を有効にし、ゲームは有効にしない(README「利用ライブラリ」egui + egui-winit)。
//! blitz_scene_conversion は描画の形式への変換のクレート(裁定待ちの語)であり、エンジンのシーンデータをレンダラーの描画シーン素材とアプリの台帳が受け取る登録へ写す。
//! blitz_design・blitz_engine・blitz_math・blitz_render・thiserror だけを知り、カタログ・ファイル・起動引数・ゲーム・エディターを知らない(参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断10」「判断15」)。
//! blitz_app の行の egui-winit は、アプリ自身が直接使わなくなった後も、blitz_display の行を包むために残す。blitz_display を通してゲームの実行ファイルへ入る。blitz_app の行の blitz_design は、アプリ自身が設計解釈マーカーを付けるためにも使う。
//! blitz_editor_draw_bundle はエディターだけが使う描画束の登録の部品(クレート名は裁定待ちの語)であり、層4・層5のコア・道具の画面・ゲームを知らない。
//! blitz_editor はエディターの実行ファイル(層6。コンポジションルート。クレート名は仮の名前)であり、共有の層ではない。sengen_egui は、この行と blitz_editor_view の行と blitz_chunk_editing_view の行と blitz_timeline_editing_view の行と blitz_model_editing_view の行と blitz_editor_ui_catalog の行にだけ書く。
//! blitz_editor_ui_catalog は UI のカタログの実行ファイル(実行ファイルだけのクレート。クレート名は仮の名前であり裁定待ちの語)であり、共有の層ではない。エディターとは別の開発の道具で、エディター基盤の画面(blitz_editor_view)の描き手を借りて、SengenEgui の部品の種類と状態をエディターのデザインで並べる。blitz_editor・エンジン・ゲームのクレートを知らない。blitz_art_nouveau_ornament は、マスの注記に出す計測値の計算と下限の関数を呼ぶためだけに使う。計測の関数を製品のクレートの公開の面に載せないため、blitz_editor_view を通さず直接に依存する。blitz_file は書き出しの出力先のパスを宣言するためだけに使う。blitz_editor_core は、値の欄の見本として `確定前の欄の変更::値の欄を組む` へ渡す欄の記述(`インスペクターの欄`・`欄の値`・`欄の色` など層3の型)を作るためだけに使う。blitz_editor_view は層3の型を再公開しないので、同じ型を2つのクレートの道から呼べる形にせず、カタログが層3へ直接依存する(道具から画面の層とその下の層へ向かう1方向)。blitz_render は描画の失敗の型と、書き出しで読み戻した提示画像の型を名指すためだけに、egui は画面の描画が引数に取る型と、書き出しで egui が使った領域を読むためだけに使う(参照: `_doc/設計/UIのカタログの実装の設計.md` の2節)。
//! blitz_editor は Web ゲートウェイ(blitz_editor_gateway)と Web の契約(blitz_editor_web_core)を配線する層でもあり、イベントループの出来事で要求を受けて返すために tokio(機能 sync だけ)を使う。実行時は動かさず、実行時を持つのはゲートウェイである。
//! blitz_editor_view はエディター基盤の画面(層4。クレート名は裁定待ちの語)であり、blitz_display・sengen_egui・egui・blitz_design と、層3の blitz_editor_core と、座標軸と幾何の型の blitz_math と、時間軸の部品が受け渡す時刻と時間差の型の blitz_timeline と、ミュシャ風の装飾の2つのクレート(blitz_art_nouveau_ornament と blitz_art_nouveau_ornament_egui)と、OS 標準の画面の rfd と、QR コードの升目を作る qrcode だけを知る。rfd と qrcode はこの行にだけ書く(判断19・判断5)。エンジン・見え方・地形・winit・ゲームドメインを知らないことをこの表が課す。
//! blitz_chunk_editing_view はチャンク編集の道具の画面(層5のうち画面を持つ側。クレート名は裁定待ちの語)であり、道具のコアのファイルを地形のベイクと描画の形式への変換を通してレンダラーへ渡す。
//! 道具の画面だけが描画のクレートを知ってよく、道具のコアの行には書かない(参照: `_doc/設計/ネイティブ版エディター基盤.md`「層と依存の向き」「判断18」)。
//! blitz_editor と blitz_engine_shared のビルドスクリプトがアプリのアイコンを埋め込むために使う winresource は組み立て用の依存(`[build-dependencies]`)であり、成果物へ入らないためこの表は数えない(`cargo設定ファイルの解析`)。採否はREADMEの採用審査とワークスペースの依存の機能台帳が持つ。
//! ゲームの実行ファイルとゲームドメインの行に blitz_editor を書かないことが、ゲームがエディターを知らないことの強制である(参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断1」「判断9」「判断10」)。
//! blitz_art_nouveau_ornament はミュシャ風の装飾の核(クレート名は裁定待ちの語)であり、植物と二重線の輪郭を Canvas の描き方を写した描く操作の列へ書く。blitz_design と thiserror だけを知り、egui を知らないことをこの表が課す。
//! blitz_art_nouveau_ornament_egui はその描く操作の列を egui の図形へ変えるクレート(裁定待ちの語)であり、核と blitz_design と egui だけを知る。Canvas の再現の判断をこの1か所に閉じる。
//! どちらもエディターだけが使い、ゲームの実行ファイルの側の行(blitz_app と共有の層)に書かないことが、ゲームの実行ファイルに入らないことの強制である(参照: `_doc/設計/ミュシャ風の装飾/任務Aの設計.md` の節2と判断1)。
//! blitz_component_behavior はコンポーネントの基本的な振る舞い(trait)と不変の識別子だけを持つクレートであり、配布するゲームに入るので、設計解釈マーカーのための blitz_design(依存ゼロ)のほかには依存しない。
//! blitz_game_catalog はゲームの物とコンポーネントの目録の型と目録のファイルの読み書きのクレートであり、serde と serde_json と、設計解釈マーカーのための blitz_design と、目録のファイルのパスを宣言するための blitz_file(どちらも依存ゼロ)だけを知り、エンジンにもエディターにも依存しない。ゲームのクレートは feature editor のときだけ、プレハブのコアと層5の画面と層6は常に使う(参照: `_doc/設計/パーツとゲームの物の木の実装/任務Bの作戦と境目の契約.md` の「持ち主と依存の向き」)。
//! blitz_game_derive はゲームの物の型・ゲームのコンポーネント・欄の選択肢の derive を書く手続きマクロのクレートであり、syn・quote・proc-macro2 だけを知る。書く実装が名指す振る舞いのクレートと目録のクレートには依存せず、展開先がそれらに依存する(参照: README「利用ライブラリ」syn + quote + proc-macro2 の採用審査)。
//! blitz_game_catalog_export は目録を書き出す実行ファイルであり、ゲームのクレートと目録のクレートと、引数のプロジェクトフォルダーを絶対パスにする blitz_file と、プロジェクトフォルダーの直下の項目の表から作業フォルダー(`.blitz/`)のディレクトリを組む blitz_editor_core だけを知る。この実行ファイルはエディターのプロジェクトフォルダーへ書く道具なので、エディターのプロジェクトフォルダーの決まりを知ってよい。目録のクレートと blitz_editor_core は自分の feature editor のときだけ持つ。
//! blitz_game_rules の blitz_component_behavior と blitz_game_derive は見本のゲームの物の型とゲームのコンポーネントの derive のため、blitz_game_catalog は feature editor のときだけ持つ任意の依存である。blitz_engine_shared の3つは、共有DLLの依存の包含の検査がゲームのクレートの依存(任意の依存を含む)を包むことを求めるためである。
//! blitz_person は実行時の人物の名簿であり、配布するゲームに入る。エディターの核も serde も知らない。
//! blitz_person_editing_core は人物定義の核(層5)であり、エンジンも描画もゲームも実行時の形も知らない。
//! blitz_progress は章と時間帯の名前の一覧(進行の定義)と、名前から番号を特定する規則と、番号で書いた進行の条件の判定を持ち、配布するゲームとエディターの両方が使う。設計解釈マーカーのための blitz_design と thiserror だけを知り、serde・エディターの核・エンジン・会話を知らない。
//! blitz_rpg_conversation は会話の場面の判定の規則と台詞の識別子の値の型を持ち、配布するゲームとエディターの両方が使う。blitz_design と blitz_progress だけを知り、serde・エディターの核・エンジンを知らない。
//! blitz_progress_editing_core は進行の定義のファイルの保存の形と読み込みを持つ(層5)。進行の定義の型を持つ blitz_progress と層3と保存の形の serde と serde_json と thiserror だけを知り、エンジン・ゲーム・人物を知らない。
//! blitz_audio_output が cpal に依存するのは Windows のビルドだけである(参照: `_doc/設計/声の再生の最小の通しの実装の設計.md` の判断2)。

use super::共有の層の包含の検査::共有の層の宣言;

/// @explain @purpose 共有の層の包含の検査が違反を指すファイル。この表そのものであり、ファイル名を文字列で書き写さず`file!()`で名乗る。
pub(super) const 台帳のファイル: &str = file!();

/// @explain ゲームの実行ファイルとエディターの両方が使う共有の層のクレートと、その依存を包まなければならないゲームの実行ファイルのクレート。
pub(super) const 共有の層: 共有の層の宣言 = 共有の層の宣言::new(
    "blitz_app",
    &[
        "blitz_appearance",
        "blitz_audio",
        "blitz_audio_output",
        "blitz_display",
        "blitz_game_host",
        "blitz_running_world",
        "blitz_scene_conversion",
        "blitz_shader_spirv",
        "blitz_timeline",
    ],
);

pub(super) const 白リスト: [(&str, &[&str]); 71] = [
    ("blitz_design", &[]),                            // 共通の設計語彙。依存ゼロの最下層
    ("blitz_design_verification", &["blitz_design"]), // 命題と検証の共通語彙の正本。ドメインもxtaskも知らない
    ("blitz_math", &["glam"]),
    ("blitz_collision", &["blitz_math", "thiserror"]), // 衝突数学層。世界もチャンクもアセットもGPUも知らない
    ("blitz_file", &[]),                               // 一時ファイル経由の書き込みの正本。依存ゼロ
    ("blitz_log", &["blitz_file", "log", "time"]),     // 同期ログと時刻の書式の共有の最下層。登録はblitz_editorだけが行う。timeはOSの地域の時差を読むためだけに使う
    ("blitz_engine", &["blitz_audio", "blitz_collision", "blitz_design", "blitz_file", "blitz_math", "blitz_render", "blitz_timeline", "thiserror"]), // blitz_file は実行時アセットのパスを宣言するため。blitz_audio は音の波形の実行時形式のため。blitz_timeline は、アニメーションクリップの時刻の整数の単位(フリック)と区間探しをエディターと共有するため。blitz_design は、実行用のプレハブに設計解釈マーカー(M共有される不変Data)を付けるため
    ("blitz_assembly", &["blitz_engine", "blitz_math", "thiserror"]),                                                                                 // 部品の接合と組み立ての層。glTFもファイルシステムも知らない
    ("blitz_timeline", &["blitz_design", "blitz_math", "thiserror"]), // タイムラインの形と再生の規則と、整数の時刻のキーの列の区間探し。本番のゲームとエディターが使う。blitz_math は区間内の割合と秒を返すため。serde もエディターも知らない
    ("blitz_progress", &["blitz_design", "thiserror"]),               // 進行の定義(章と時間帯の名前の一覧)と番号で書いた進行の条件。本番のゲームとエディターが使う。serde もエディターもエンジンも会話も知らない
    ("blitz_rpg_conversation", &["blitz_design", "blitz_progress"]),  // 会話の場面の判定と台詞の識別子。本番のゲームとエディターが使う。serde もエディターもエンジンも知らない
    ("blitz_audio", &["blitz_design", "thiserror"]),                  // 音の世界の核。波形・WAV の読み方・ミキサー。OS も機器もカタログもゲームも知らない
    ("blitz_audio_output", &["blitz_audio", "blitz_design", "cpal", "thiserror"]), // 音の世界の出口。cpal は Windows のビルドだけ。ゲームの実行ファイルとエディターの両方が、ホストの部品を通して使う
    (
        "blitz_asset_compiler",
        &[
            "blitz_assembly",
            "blitz_audio", // 声を実行時形式へ書くため
            "blitz_file",
            "blitz_collision",
            "blitz_engine",
            "blitz_math",
            "blitz_person",
            "blitz_terrain_bake",
            "gltf",
            "image",
            "rayon",
            "serde",
            "serde_json",
            "thiserror",
        ],
    ),
    ("blitz_terrain_bake", &["blitz_collision", "blitz_engine", "blitz_math", "thiserror"]), // 地形のベイク。ファイルも安定IDもコンパイル係も知らない
    ("blitz_render", &["arrayvec", "ash", "ash-window", "raw-window-handle", "glam", "thiserror", "blitz_math", "blitz_design"]), // blitz_design は変わらない値の型に設計解釈マーカーを付けるため
    ("blitz_sim", &["blitz_collision", "blitz_design", "blitz_math", "thiserror"]),          // 判断51: 手法の数学のみ。接触点集合を読むためだけにblitz_collisionを許す
    ("blitz_ecs", &["thiserror"]),                                                           // 個体群の基盤。具体ゲームも物理も描画も知らない
    ("blitz_game", &["blitz_design", "blitz_math"]),                                         // ゲームロジック層。設計解釈マーカーのためにblitz_designを許す
    ("blitz_esca", &["blitz_design", "blitz_math", "thiserror", "graphite"]),                // ゲーム『Esca』のロジック層。地点と経路の型付きのグラフのためにgraphiteを許す
    ("blitz_editor_core", &["blitz_file", "blitz_design", "blitz_math", "crc32fast", "log", "thiserror", "trash"]), // エディター基盤のコア(層3)。画面もゲームドメインも描画も知らない。trash はエクスプローラーで消したものを OS のごみ箱へ送るため(参照: `_doc/設計/エクスプローラーのファイル操作の実装の設計.md` の判断4)。座標軸と幾何の型のため(任務B のギズモの共有)。crc32fast は容れ物の形式の保存単位の照合値(CRC-32)のため(参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4)。log は末尾へ足せなかった理由を警告としてログへ書くため(`log` のマクロだけを呼び、ログをファイルへ書く crate(blitz_log)は知らない)
    ("blitz_form_version_json", &["blitz_design", "blitz_editor_core", "log", "serde", "serde_json"]), // 保存の形のバージョンの組を JSON で読み書きする規則(層3の上。層5の核と層6が使う)。log は JSON を読めなかったときの英語の詳しい内容を警告としてログへ書くため
    ("blitz_editor_web_core", &["blitz_design", "blitz_editor_core", "blitz_file", "serde", "serde_json", "thiserror", "ts-rs"]), // Web の契約。HTTP も非同期の実行時も知らない。ts-rs は機能 typescript のときだけ
    ("blitz_editor_gateway", &["axum", "blitz_editor_web_core", "blitz_file", "serde_json", "thiserror", "tokio", "tower-http"]), // Webゲートウェイ。Webの契約と、HTTPと非同期の実行時と、Webの画面フォルダーを配るtower-httpとパスの型だけを知る。層3も道具も画面も知らない
    ("blitz_chunk_editing_core", &["blitz_collision", "blitz_design", "blitz_editor_core", "blitz_math", "blitz_prefab_editing_core", "thiserror"]), // チャンク編集の道具のコア(層5)。blitz_engineを知らずチャンク座標を自分で持つ。プレハブのコアは、世界の木のチャンクの部分木を形を持たない木で持つため(`_doc/設計/世界の木の実装の設計.md` の3節)。blitz_collisionは、置いた建物の根の高さを、ゲームが焼くときと同じ地表の三角形の式(正本は blitz_collision の 升目の四隅の高さ)で求めるため
    (
        "blitz_chunk_editing_export",
        &[
            "blitz_asset_compiler",
            "blitz_audio",
            "blitz_chunk_editing_core",
            "blitz_design",
            "blitz_engine",
            "blitz_file",
            "blitz_math",
            "blitz_model_editing_core",
            "blitz_person",
            "blitz_person_editing_core",
            "blitz_prefab_editing_core",
            "blitz_prefab_editing_export",
            "thiserror",
        ],
    ), // 編集中の世界をアセットのコンパイラが読むチャンクのソースへ書き出し、実行時形式へベイクする。エディターの層と描画を知らない(参照: `_doc/設計/試遊の編集した世界の再生の実装の設計.md` の2節と3.2)。blitz_audio は声をベイクする世界の指定へ渡すため。プレハブのコアと骨格のファイルのコアは、呼び手が読んだプレハブを受け取り書き出しの参照先の表を作るため、blitz_prefab_editing_export はプレハブごとに実行用のプレハブを組むため(参照: `_doc/設計/実行中のプレハブの出し入れと描画の実装の設計.md` の決め1)
    (
        "blitz_assembled_look_export",
        &[
            "blitz_assembly",
            "blitz_asset_compiler",
            "blitz_chunk_editing_core",
            "blitz_design",
            "blitz_editor_core",
            "blitz_file",
            "blitz_gltf_import",
            "blitz_math",
            "blitz_prefab_editing_core",
            "thiserror",
        ],
    ), // 組んだ見た目の書き出し(開発用。配るエディターに入れず、blitz_editor から辿れない)。置ける建物と動物の見た目のプレハブを、ゲームと同じ組み立て規則(blitz_asset_compiler と blitz_assembly)で部品の glb から組み、blitz_gltf_import の取り込みでプレハブにして、プロジェクトフォルダーへ書く。blitz_chunk_editing_core は置ける建物と動物の表(定義とアセットの識別子)を読むため、blitz_editor_core はプロジェクトフォルダーと保存先を使うため。画面も描画もエディターの層も知らない(参照: `_doc/設計/置いた建物と動物を部品のモデルで描く実装の設計.md` の判断2・判断6と衝突カード1)
    (
        "blitz_prefab_editing_export",
        &[
            "blitz_asset_compiler",
            "blitz_design",
            "blitz_engine",
            "blitz_math",
            "blitz_model_editing_core",
            "blitz_model_runtime_mesh",
            "blitz_prefab_editing_core",
            "thiserror",
        ],
    ), // プレハブを実行用のデータ構造へコンパイルする書き出しと、骨格のファイルを骨格の実行用の形へ変換するベイク(blitz_chunk_editing_export と同じ位置)。動く部分木の根を割り出し、置き方を掛け切り、形の描き方を「まとめる・インスタンス・スキン」に分けた計画から、エンジンの実行用のプレハブの値を組む。骨格のファイルのモデルの骨格とアニメーションクリップMapから、関節の木とクリップを持つエンジンの骨格の実行用の形の値を作る。画面も egui も描画もゲームのコードも知らず、ファイルを書かない。blitz_asset_compiler は基本色の画像をテクスチャへ格納する公開の関数だけに使う(参照: `_doc/設計/プレハブの実行用のデータ構造へのコンパイルの実装の設計.md` の節「1」)
    ("blitz_story_editing_core", &["blitz_design", "blitz_editor_core", "ron", "serde", "thiserror"]), // 物語編集の道具のコア(層5)。blitz_design は型に設計解釈マーカーを付けるため。Web の契約も ts-rs も知らない。ron は移植元と同じ保存の形(RON)を読み書きするため
    (
        "blitz_person_editing_core",
        &[
            "blitz_audio",
            "blitz_chunk_editing_core",
            "blitz_design",
            "blitz_editor_core",
            "blitz_file",
            "blitz_form_version_json",
            "blitz_math",
            "blitz_progress",
            "blitz_progress_editing_core",
            "blitz_rpg_conversation",
            "serde",
            "serde_json",
            "thiserror",
        ],
    ), // 人物定義の核(層5)。エンジンも描画もゲームも実行時の形も知らない。blitz_audio は声のフォルダーの WAV を読むため
    ("blitz_story_editing_web", &["blitz_editor_core", "blitz_editor_web_core", "blitz_story_editing_core", "serde", "thiserror", "ts-rs"]), // 物語編集の道具の通信の変換(層5)。ts-rs は機能 typescript のときだけ
    (
        "blitz_person_editing_web",
        &["blitz_editor_core", "blitz_editor_web_core", "blitz_person_editing_core", "blitz_progress", "serde", "thiserror", "ts-rs"],
    ), // 人物定義の道具の通信の変換(層5)。表示用の素データのために、人物の核の参照先の読み手と判定を使う。ts-rs は機能 typescript のときだけ
    ("blitz_spec_editing_core", &["blitz_design", "blitz_editor_core", "blitz_form_version_json", "serde", "serde_json", "thiserror"]), // 仕様編集の道具のコア(層5)。Web の契約も ts-rs も知らない
    ("blitz_spec_editing_web", &["blitz_editor_core", "blitz_editor_web_core", "blitz_spec_editing_core", "serde", "serde_json", "ts-rs"]), // 仕様編集の道具の通信の変換(層5)。ts-rs は機能 typescript のときだけ
    ("blitz_timeline_editing_core", &["blitz_design", "blitz_editor_core", "blitz_form_version_json", "blitz_timeline", "serde", "serde_json", "thiserror"]), // タイムライン編集の道具のコア(層5)。画面も Web の契約も知らない。保存の形は serde_json の JSON である(参照: `_doc/設計/演出のタイムラインの実装の設計.md` の判断9)
    (
        "blitz_progress_editing_core",
        &["blitz_design", "blitz_editor_core", "blitz_file", "blitz_form_version_json", "blitz_progress", "serde", "serde_json", "thiserror"],
    ), // 進行の定義の道具のコア(層5)。エンジンもゲームも人物も知らない。保存の形は serde_json の JSON である
    ("blitz_model_editing_core", &["blitz_design", "blitz_editor_core", "blitz_math", "blitz_timeline", "image", "serde", "serde_json", "thiserror"]), // モデル編集の道具のコア(層5)。画面もゲームも知らない。blitz_timeline は、アニメーションクリップの中の時刻の整数の単位(フリック)をタイムラインと共有するために使う。保存の形は層3の容れ物の形式であり、頭と形の塊は serde_json の JSON である。image は画像の PNG と JPEG の復号と符号化(保存の形の区画の塊を含む)に使う(参照: `_doc/設計/モデル編集の道具の第1段の実装の設計.md`、`_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の判断4)
    (
        "blitz_prefab_editing_core",
        &["blitz_design", "blitz_editor_core", "blitz_game_catalog", "blitz_math", "blitz_model_editing_core", "serde", "serde_json", "thiserror"],
    ), // プレハブの編集のコア(層5)。ゲームオブジェクトの木・形Map・ファイル全体の値・プレハブのコマンド・保存の形を持つ。画面も描画も egui もゲームのコードも知らない。ゲームのコンポーネントとゲームの物の型と参照は目録のクレートの値と識別子の型で持ち、目録そのものは読まない(契約B1)。頭は serde_json の JSON であり、形とモデルの骨格と区画の塊はモデル編集のコアの部品で読み書きする(参照: `_doc/設計/パーツとゲームの物の木.md` の判断7、`_doc/設計/パーツとゲームの物の木の実装/作戦と境目の契約.md`)
    ("blitz_model_runtime_mesh", &["blitz_design", "blitz_engine", "blitz_math", "blitz_model_editing_core"]), // 形をエンジンのメッシュにする変換(層5のうち画面を持たない側)。面を扇に分ける分け方・面ごとの平らな法線と接線・UV・材質スロットの割り振り・描画の材質を持つ。エディターの表示とプレハブのコンパイルが同じ変換を通り、エディターで見た形とゲームで見える形を食い違わせないために、画面から分けて置く。egui も描画も知らない(参照: `_doc/設計/プレハブの実行用のデータ構造へのコンパイルの実装の設計.md` の決め5)
    (
        "blitz_gltf_import",
        &[
            "base64",
            "blitz_design",
            "blitz_editor_core",
            "blitz_math",
            "blitz_model_editing_core",
            "blitz_prefab_editing_core",
            "gltf",
            "thiserror",
            "urlencoding",
        ],
    ), // glTF の取り込み(層5のうち画面を持たない側)。glTF のバイト列と外部の参照の中身から、ノードの木・材質・画像・メッシュの材料と知らせを作り、プレハブのコマンドへ組む。コアの2つは glTF を知らないままにし、ファイルシステムにも画面にも触らない。base64 は .gltf の中の data: の URI を読み、urlencoding は URI の % の符号化を戻して相対パスの表記にする。blitz_editor_core は組んだコマンドをプレハブの確認(編集できるファイルの checkコマンド)に1回通すため(参照: `_doc/設計/glTFの取り込みの実装の設計.md` の決め1)
    (
        "blitz_timeline_editing_view",
        &["blitz_design", "blitz_editor_core", "blitz_editor_view", "blitz_timeline", "blitz_timeline_editing_core", "sengen_egui"],
    ), // タイムライン編集の道具の画面(層5)。タイムラインのパネルの木を SengenEgui で組み、操作コマンドだけを作る(参照: `_doc/設計/演出のタイムラインの実装の設計.md` の判断10)
    (
        "blitz_model_editing_view",
        &[
            "blitz_design",
            "blitz_display",
            "blitz_editor_core",
            "blitz_editor_draw_bundle",
            "blitz_editor_view",
            "blitz_engine",
            "blitz_game_catalog",
            "blitz_gltf_import",
            "blitz_math",
            "blitz_model_editing_core",
            "blitz_model_runtime_mesh",
            "blitz_prefab_editing_core",
            "blitz_render",
            "blitz_scene_conversion",
            "blitz_timeline",
            "sengen_egui",
            "thiserror",
        ],
    ), // モデル編集の道具の画面(層5)。モデル編集のパネルの木を SengenEgui で組み、プレハブの「映している形」を読み、プレハブのコマンドだけを作る。モデルの表示のために、描画の形式への変換(blitz_scene_conversion)とレンダラー(blitz_render)とエンジンの語彙(blitz_engine)を知る。骨の端の丸を画素の位置で作るために、物理画素の実数(blitz_display)も知る。アニメーションのパネルが、アニメーションクリップの中の時刻と層4の時間軸の部品の時刻を直すために、時刻と時間差の型(blitz_timeline)も知る。glTF の取り込みのクレートを、木の一覧のパネルが取り込むときに呼ぶ(参照: `_doc/設計/モデル編集の道具の第1段の実装の設計.md`・`_doc/設計/glTFの画面からの取り込みの実装の設計.md`)
    ("blitz_shader_spirv", &[]),                                                                                            // シェーダーのSPIR-Vのバイト列。依存ゼロで、blitz_renderを知らない
    ("blitz_appearance", &["blitz_engine", "blitz_math", "blitz_render", "thiserror"]),                                     // 見え方の描画入力の組み立て。起動引数もゲームもエディターもeguiも知らない
    ("blitz_display", &["blitz_design", "blitz_render", "blitz_shader_spirv", "winit", "thiserror", "egui", "egui-winit"]), // アプリのウインドウ。見え方もゲームもエディターもsengen_eguiも知らない
    ("blitz_scene_conversion", &["blitz_design", "blitz_engine", "blitz_math", "blitz_render", "thiserror"]),               // 描画の形式への変換。カタログもファイルも起動引数もゲームもエディターも知らない
    ("blitz_editor_draw_bundle", &["blitz_engine", "blitz_render", "blitz_scene_conversion", "thiserror"]),
    ("blitz_art_nouveau_ornament", &["blitz_design", "thiserror"]),                               // ミュシャ風の装飾の核。egui もエディターの層もゲームも知らない
    ("blitz_art_nouveau_ornament_egui", &["blitz_art_nouveau_ornament", "blitz_design", "egui"]), // ミュシャ風の装飾を egui の図形へ変える。sengen_egui もエディターの層もゲームも知らない
    ("blitz_world_execution", &["blitz_design", "blitz_engine", "blitz_game", "blitz_math", "blitz_person", "blitz_render", "thiserror"]), // 世界実行。ゲームの世界を固定刻みで進めて描画への供給を答える。実行時の人物の名簿(blitz_person)を読んでゲームへ渡す。winit・egui・blitz_display・blitz_app・具体のゲームの規則の実装を知らない
    ("blitz_component_behavior", &["blitz_design"]),                                                                                       // コンポーネントの基本的な振る舞い。配布するゲームに入るので依存は設計解釈マーカーだけ
    ("blitz_game_catalog", &["blitz_design", "blitz_file", "serde", "serde_json"]),                                                        // ゲームの物とコンポーネントの目録。エンジンもエディターも知らない
    ("blitz_person", &["blitz_design", "blitz_engine", "blitz_file", "blitz_math", "blitz_progress", "blitz_rpg_conversation", "thiserror"]), // 実行時の人物の名簿。配布するゲームに入る。人物の台本が、進行の条件(blitz_progress)と会話の場面の判定の規則(blitz_rpg_conversation)の型を持つために、この2つを知る。エディターの核も serde も知らない
    ("blitz_game_derive", &["proc-macro2", "quote", "syn"]),                                                                                  // ゲームの物の型とコンポーネントと欄の選択肢の derive。字句を読む道具だけを知る
    (
        "blitz_game_rules",
        &[
            "blitz_component_behavior",
            "blitz_design",
            "blitz_engine",
            "blitz_game",
            "blitz_game_catalog",
            "blitz_game_derive",
            "blitz_math",
            "blitz_person",
            "blitz_progress",
            "blitz_render",
            "blitz_rpg_conversation",
            "blitz_world_execution",
        ],
    ), // blitz_progress と blitz_rpg_conversation は、町の会話が今の時点を持ち、台本の場面を判定して会話を選ぶために知る(参照: `_doc/設計/会話の台本の実行時の形とベイクの実装の設計.md` の3節)。2つのゲームの規則の実装と derive の見本。設計解釈マーカーのためにblitz_designを許す。blitz_game_catalog は feature editor のときだけ。winit・egui・blitz_display・blitz_appを知らない
    ("blitz_game_catalog_export", &["blitz_editor_core", "blitz_file", "blitz_game_catalog", "blitz_game_rules"]), // 目録を書き出す実行ファイル。blitz_game_catalog と blitz_editor_core は feature editor のときだけ
    (
        "blitz_engine_shared",
        &[
            "blitz_appearance",
            "blitz_audio",
            "blitz_collision",
            "blitz_component_behavior",
            "blitz_design",
            "blitz_display",
            "blitz_engine",
            "blitz_file",
            "blitz_game",
            "blitz_game_catalog",
            "blitz_game_derive",
            "blitz_math",
            "blitz_person",
            "blitz_progress",
            "blitz_render",
            "blitz_rpg_conversation",
            "blitz_running_world",
            "blitz_scene_conversion",
            "blitz_shader_spirv",
            "blitz_sim",
            "blitz_world_execution",
            "arrayvec",
            "ash",
            "ash-window",
            "egui",
            "egui-winit",
            "glam",
            "log",
            "raw-window-handle",
            "thiserror",
            "winit",
        ],
    ), // エンジンの共有DLL。blitz_progress と blitz_rpg_conversation は、ゲームへ渡す人物の名簿の中身の型のコードを共有のDLLに置くために知る(参照: `_doc/設計/会話の台本の実行時の形とベイクの実装の設計.md` の14.1の5)。ソースは依存の再公開だけで、エディターとゲームのDLLが同じエンジンを共有する。開発中のビルドだけに入る(参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節)。blitz_audio はエンジンの依存を包むため
    ("blitz_dev_build_record", &["blitz_file"]), // 開発中のビルドの記録の形と内容の識別値の計算。xtask と読み込み器が依存する。ゲーム・エンジン・エディターを知らない(参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節「ビルドの記録のクレート」)
    ("blitz_game_dll_loader", &["blitz_world_execution", "blitz_dev_build_record", "blitz_file", "libloading", "thiserror"]), // ゲームのDLLの読み込み器。開発中のエディターだけが依存する(参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節)
    ("blitz_game_rules_dll", &["blitz_engine_shared", "blitz_game_rules"]), // ゲームの規則の実装をDLLとして組む。開発中のビルドだけに入る(参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節)
    (
        "blitz_running_world",
        &[
            "blitz_appearance",
            "blitz_audio",
            "blitz_engine",
            "blitz_game",
            "blitz_math",
            "blitz_render",
            "blitz_scene_conversion",
            "blitz_sim",
            "blitz_world_execution",
            "thiserror",
        ],
    ), // 動いている世界。ウインドウ・イベントループ・画面へ重ねるUI・起動引数・具体のゲームを知らない。blitz_audio はカタログから声を読んで返すため
    (
        "blitz_game_host",
        &[
            "blitz_appearance",
            "blitz_audio",
            "blitz_audio_output",
            "blitz_engine",
            "blitz_file", // 既定の実行時アセットフォルダーを導く入口 `ビルドの出力のパス` を blitz_app から移したため(任務1b-3b-B の U6)
            "blitz_game",
            "blitz_math",
            "blitz_render",
            "blitz_running_world",
            "blitz_world_execution",
            "egui",
            "thiserror",
            "winit",
        ],
    ), // ホストの部品。winit の出来事からゲームとカメラへの入力を確定する処理・ゲーム画面の板の描画・シーンの既定からの再生の構成値の組み立て。ウインドウ・イベントループ・起動引数・具体のゲーム・エディターを知らない。ゲームの実行ファイルとエディターの両方が使う(参照: `_doc/設計/試遊のホストの部品の実装の設計.md` の2節)。blitz_audio と blitz_audio_output は声の出口のため
    (
        "blitz_app",
        &[
            "blitz_appearance",
            "blitz_audio",        // 共有の層の行を包むため
            "blitz_audio_output", // 共有の層の行を包むため
            "blitz_file",         // ホットリロードの検収が生成台帳を書き戻すとき、資産のコンパイラと同じ一時ファイル経由の書き込みを使う
            "blitz_design",       // 設計解釈マーカーを付けるため。共有の層のblitz_displayの行を包むためにも要る
            "blitz_display",
            "blitz_engine",
            "blitz_game",
            "blitz_game_host",  // ホストの部品。winit の出来事の確定とゲーム画面の板の描画を共有の層から使う
            "blitz_game_rules", // 具体のゲームの規則の実装。ゲームの選択のmatchが組む
            "blitz_math",
            "blitz_render",
            "blitz_running_world", // 動いている世界。ホストがウインドウの側から1描画ずつ進める
            "blitz_scene_conversion",
            "blitz_shader_spirv",
            "blitz_sim",
            "blitz_world_execution", // 世界実行。ホストが毎描画に呼んでゲームの世界を進める
            "cpal",                  // 共有の層の行を包むため
            "winit",
            "thiserror",
            "egui",
            "egui-winit", // アプリは直接使わないが、共有の層のblitz_displayの行を包むために要る
        ],
    ),
    (
        "blitz_app_dev",
        &[
            "blitz_app",             // 本体。開発用の画面と開発用の入力の台本を差し込む入口と、その材料の型を使う。本体はこのクレートを知らない
            "blitz_appearance",      // 露出倍率。露出スライダーが動かす
            "blitz_design",          // 設計解釈マーカー。入力の台本の値の型に付ける
            "blitz_file",            // 絶対ファイルパス。`--input-script` の台本のファイルを読む
            "blitz_game",            // 移動状態と遮蔽の判定。移動とカメラの計器の面が並べる
            "blitz_running_world",   // アニメーションのブレンド係数と描画機会の番号。ブレンドのスライダーが動かし、入力の台本が描画機会と比べる
            "blitz_world_execution", // 移動とカメラの計器の型。開発用の画面が値を並べる
            "egui",
            "thiserror", // 入力の台本の読み込みのエラー型
            "winit",     // メインのウインドウの出来事のF3キーを読み、入力の台本のキーを winit のキーで表す
        ],
    ), // 開発用の実行ファイル。本体の入口へ開発用の画面と開発用の入力の台本を差し込んで起動する
    (
        "blitz_editor_dev",
        &[
            "blitz_chunk_editing_core",
            "blitz_chunk_editing_view",
            "blitz_design",
            "blitz_display",
            "blitz_editor",
            "blitz_editor_core",
            "blitz_editor_view",
            "blitz_engine",
            "blitz_engine_shared", // feature 試遊のときだけ入る任意の依存。ゲームのDLLと同じエンジンの共有DLLを読み込む側のリンクに使う(参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節)
            "blitz_log",
            "blitz_math",
            "blitz_render",
            "image", // 再生の台本が、読み戻したゲームビューの絵を PNG に符号化する
            "thiserror",
            "winit", // 再生の台本のキーを、ゲームの入力の台本と同じ winit のキーで表す
        ],
    ),
    (
        "blitz_editor_view",
        &[
            "blitz_art_nouveau_ornament",      // ミュシャ風の装飾の植物の場面を組む
            "blitz_art_nouveau_ornament_egui", // ミュシャ風の装飾の枠と部品の描き手が図形を受け取る
            "blitz_design",
            "blitz_display",
            "blitz_editor_core", // ファイルの開閉が層3の開いている編集ファイルを持つ
            "blitz_math",        // 座標軸と幾何の型のため(任務B のギズモの共有)
            "blitz_timeline",    // 時間軸の部品が、時刻と時間差の型だけを受け渡す(タイムラインの形・クリップの種類は知らない)
            "egui",
            "log",    // ログの書き手を知らずに失敗を出す
            "qrcode", // Web の画面のパネルの QR コードの升目を作る。依存してよいのはこの行だけである(判断5)
            "rfd",    // OS 標準の保存先の選択と確認の画面。依存してよいのはこの行だけである(判断19)
            "sengen_egui",
            "serde", // パネルの番号を、パネルの並べ方と一緒に利用者ごとの設定へ保存する
            "thiserror",
        ],
    ), // エディター基盤の画面(層4)。エンジンも見え方も地形もwinitもゲームドメインも知らない
    (
        "blitz_editor_ui_catalog",
        &[
            "blitz_art_nouveau_ornament", // マスの注記に出す計測の計算と下限の関数を呼ぶために使う
            "blitz_design",
            "blitz_display",
            "blitz_editor_core", // 値の欄の見本として渡す欄の記述(層3の `インスペクターの欄`・`欄の値`・`欄の色`)を作るために使う
            "blitz_editor_view", // ミュシャ風の装飾の描き手と、画面のデザインと、パネルの並べ方を、エディターの画面と同じ型から得る
            "blitz_file",        // 書き出しの出力先のパスを宣言するために使う(出力フォルダーと、書き出すファイルの名前)
            "blitz_render",      // 描画の失敗の型を名指すためだけに使う。書き出しで読み戻した提示画像の型にも使う
            "egui",              // 画面の描画が引数に取る egui の本体の型だけに使う。書き出しで egui が使った領域を読むためにも使う
            "sengen_egui",
            "thiserror",
            "winit",
        ],
    ), // UI のカタログの実行ファイル(エディターとは別の開発の道具)。エディター本体(blitz_editor)・エンジン・ゲームを知らない。実行ファイルだけのクレートであり、ほかのクレートは依存できない
    (
        "blitz_chunk_editing_view",
        &[
            "blitz_chunk_editing_core", // チャンク編集の道具の画面(層5)は、道具のコアのファイルを絵へ変える(判断18)
            "blitz_design",
            "blitz_display",     // シーンビューの中の画素の位置を、アプリのウインドウが公開する物理画素の実数で測る
            "blitz_editor_core", // ブラシのドラッグが層3の開いている編集ファイルから見込みを始める
            "blitz_editor_draw_bundle",
            "blitz_editor_view", // ブラシの設定のパネルを層4の道具のパネルとして差し込む
            "blitz_engine",
            "blitz_math",
            "blitz_prefab_editing_core", // 選んでいる物に世界の木のゲームオブジェクトの識別子を持つ
            "blitz_render",
            "blitz_scene_conversion",
            "blitz_terrain_bake",
            "rayon",       // ブラシが触ったチャンクが2つ以上のとき、チャンクごとの頂点の再ベイクを別のスレッドで並べて行う
            "sengen_egui", // ブラシの設定のパネルの木を組む
            "thiserror",
        ],
    ),
    (
        "blitz_editor",
        &[
            "blitz_appearance",
            "blitz_chunk_editing_core",   // 開いている世界のファイルと編集中のチャンクを層5の型で扱う
            "blitz_chunk_editing_export", // feature 試遊のときだけ入る任意の依存。編集中の世界の書き出しを使う(参照: `_doc/設計/試遊の編集した世界の再生の実装の設計.md` の2節)
            "blitz_chunk_editing_view",
            "blitz_design",
            "blitz_dev_build_record", // feature 試遊のときだけ入る任意の依存。開発中のビルドの記録の形と識別値を使う(参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節)
            "blitz_display",
            "blitz_editor_core", // 開いているファイルの管理・編集ファイルの識別子・プロジェクトとパスの型・利用者ごとの設定のパス・保存の形のバージョンを、層3の型で扱う
            "blitz_editor_draw_bundle",
            "blitz_editor_gateway", // Web ゲートウェイを画面なしの起動で起動し、要求の届け先を実装して配線する
            "blitz_editor_view",
            "blitz_editor_web_core", // 要求の受け手・起動の印・登録簿を作る
            "blitz_engine",
            "blitz_engine_shared", // feature 試遊のときだけ入る任意の依存。ゲームのDLLと同じエンジンの共有DLLを読み込む側のリンクに使う(参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節)
            "blitz_form_version_json",
            "blitz_game_catalog",    // 目録のファイルを読んで目録の状態にし、プレハブを映すパネルへ届ける(目録のファイルのパスの宣言を使う)
            "blitz_game_dll_loader", // feature 試遊のときだけ入る任意の依存。ゲームのDLLを読み込む(参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節)
            "blitz_game_host",       // feature 試遊のときだけ入る任意の依存。再生のホストの部品(入力の確定・ゲーム画面の板の描画)を使う(参照: `_doc/設計/試遊のホストの部品の実装の設計.md` の2節)
            "blitz_log",             // ログの書き手を作り、プロセス全体の受け手とpanicフックへ登録する
            "log",
            "blitz_math",
            "blitz_render",
            "blitz_running_world", // feature 試遊のときだけ入る任意の依存。再生の層の実装が動いている世界を起動して進める
            "blitz_scene_conversion",
            "blitz_person_editing_web",    // 人物定義の道具を、ビルドの種類と起動の仕方に依らず登録する
            "blitz_spec_editing_web",      // 仕様編集の道具を、ビルドの種類と起動の仕方に依らず登録する
            "blitz_story_editing_web",     // 物語編集の道具を、ビルドの種類と起動の仕方に依らず登録する
            "blitz_timeline_editing_core", // タイムラインのファイルの種類を、Web の変換を持たない種類として登録し、プロジェクトフォルダーのファイルとして作る・開く
            "blitz_model_editing_core",    // 層6の道具が、形のコマンドとファイル全体の値のコマンドを組み、仮に適用する
            "blitz_model_editing_view",    // モデルのパネルの値を、エディターのパネルの層で持つ(層6)
            "blitz_person_editing_core",   // 必須の依存。再生の前の書き出しへ渡す人物のフォルダーの読みが使う
            "blitz_prefab_editing_core",   // プレハブのファイルの種類を、Web の変換を持たない種類として登録し、開いているプレハブごとの選びを持つ
            "blitz_timeline_editing_view", // タイムラインのパネルの値を、エディターのパネルの層で持つ(層6)
            "blitz_world_execution",       // feature 試遊のときだけ入る任意の依存。再生の層の実装が動いている世界を起動して進める
            "sengen_egui",                 // 日本語フォントの候補をアプリのウインドウへ渡す。共有の層の行へは書かない
            "serde",                       // パネルの並べ方とシーンビューごとの視点を利用者ごとの設定として保存する
            "serde_json",                  // 利用者ごとの設定のファイルの形
            "thiserror",
            "tokio", // 変更の通知の broadcast と、返事の oneshot の送信側を、実行時を持たずに使う(機能 sync だけ)
            "winit",
        ],
    ),
    (
        "xtask",
        &[
            "blitz_asset_compiler",
            "blitz_design_verification",
            "blitz_dev_build_record",
            "blitz_file",
            "blitz_log",
            "blitz_math",
            "crossterm",
            "ctrlc",
            "serde_json",
            "win32job",
        ],
    ), // UTCの書式を含め検収がコピーを持たないための例外
    (
        "editor_server",
        &["serde", "serde_json", "thiserror", "axum", "tokio", "tower", "tower-http", "ts-rs", "blitz_asset_compiler", "blitz_file", "blitz_engine"],
    ),
];
