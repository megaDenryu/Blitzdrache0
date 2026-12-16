# ユビキタス言語

ユビキタス言語とは、オーナーとの対話で合意した語彙(確定した語)と、実装の途中でAIが作りオーナーの裁定をまだ受けていない語(裁定待ちの語)を、区切られたドメインごとに置いたフォルダのことである。全ドキュメント・全コード・全会話は、この語彙を使う。DDDの原則に従い、同じ概念には常に同じ語を使い、コード上の日本語命名もこの語彙に一致させる。ただし、画面の語はオーナーが製品の都合で替えることがある。そのとき、書き手は画面の呼び名だけを替え、種類や物を見分ける名前と保存したデータは替えない(`.claude/規約/命名と語彙.md` の「見分ける名前と画面の呼び名を、同じ文字列で兼ねない」)。

## 読み方

書き手は、全部を読まない。読む範囲は、知らない語を検索して決めるのではなく、触る領域で決める。

- 確定した語は、触る領域の区切られたドメインのフォルダの中の、題目ごとのフォルダの `確定した語.md` を読む
- 裁定待ちの語は、触るファイルのクレートと、その `src` の直下のモジュールごとのファイル `<区切られたドメイン>/裁定待ちの語/<クレート>/<モジュール>.csv` を読む。裁定待ちの語は合意済みの語彙ではない
- 各件を登録した作業の前置きの説明は `裁定待ちの語の見出しごとの説明.md` にある

区切られたドメインのフォルダは、それぞれ1語1義が成り立つ範囲を表す。区切られたドメインが違えば同じ表記が別の語でありうる。`腕` は共通ではRustの `arm` の直訳であるため使わないが、物理ではてこの腕を指す正しい語である。詳細は `.claude/規約/命名と語彙.md` の「区切られたドメイン」にある。

## 確定した語

確定した語は、対話で合意した語彙を記録する正本である。登録という行為が語の妥当性を証明することはない。親と実装員は、裁定を受けていない語を `確定した語.md` へ書かない。定義の変更は `確定した語.md` の改訂として行う。

注意: 確定した語の大半はオーナーの裁定を経ていない。AIが実装の都合で登録した語が混ざっている。全件の監査は [Issue #155](https://github.com/megaDenryu/Blitzdrache0/issues/155) が領域ごとに進めており、それが済むまで、確定した語は裁定済みの語と未監査の語を混ぜて持つ。

## 裁定待ちの語

裁定待ちの語に登録するのは、新しいドメイン用語だけである。ドメイン用語の定義と、識別子の名前を登録しないことは、スキル `translation-choice` の「新しい語の導入」にある。実装員は、既存の語では表せないドメインの概念に出会ったとき、その場で名前を決めてよい。決めた名前は案であり、その語を使っているファイルのクレートとモジュールに当たる `<区切られたドメイン>/裁定待ちの語/<クレート>/<モジュール>.csv` へ1件を足してから使う(ファイルが無ければ作る)。手順の全文はCLAUDE.md「新しいドメイン概念と語彙の導入」にある。

**置く名前は、Gemini を通したものにする。** 語を足す前に(名前を変えるときも)、親はその名前を使うコードを型 `キモい日本語チェック修正員` に通し、Gemini が直した名前と言い回しを置く(手順は `.claude/GlobalAI/skills/訳語の選び方.md` の「新しい語の導入」)。オーナーの決定である(2026-11-19)。

1件につき、次の7つを書く。表の1行で書くか、語を見出しにして残りを箇条書きにする。

- **語**
- **区切られたドメイン**: 共通・描画・物理・ゲーム実行・ECS・資産ストリーミング・エディター・開発基盤のどれか
- **暫定の定義**: 「Xとは〜のことである」の形で書く
- **使っている場所**: その語を識別子または文書で使っているファイルのパス
- **既存語で表せないと考えた理由**: どの既存語を検討し、なぜ足りないと判断したか
- **Gemini のチェック**: Gemini を通したら `o`、まだなら `x`。Gemini を使えないとき(agy の無い PC・起動が拒まれたとき)は `x` で置き、使えるようになったら通して直す
- **Gemini の改名案**: Gemini が名前を見て書く新しい名前か `変えない`。リネーム員がその名前へリネームし終えたら空にし、Gemini のチェックを `o` にする。ふだんは空である

Gemini が裁定待ちの語の名前や定義を直したときは、同じ回で、その語を使うリポジトリの中の識別子・コメント・ドキュメントも全部その語へ変えさせる(オーナーの決定。2026-11-19)。Gemini に改名案だけを書かせたときは、同じ回で、リネーム員(Haiku)が案のとおりに変える(オーナーの決定。2026-11-19。手順の例は `_doc/設計/裁定待ちの語をGeminiに通す作戦/`)。用語集とコードで同じ概念の名前が割れると、後の書き手が2つの名前を使い分け、どちらが正しいか分からなくなるためである。

裁定はオーナーが自分の時期にする。親とサブエージェントは、オーナーへ裁定を求めず、語の裁定を仕事の候補にも上げない(オーナーの決定。2026-11-19。原文: 「その後未裁定語は私が勝手に裁定する。お前から俺に裁定してくださいとかタスクに上げたりしないこと。」)。

裁定が済んだら、親は裁定待ちの語のファイルから項目を消す。親は、採用なら該当の題目の `確定した語.md` へ定義を移し、必要なリネームを行う。親は、却下なら既存語へ戻すか、概念そのものを畳む。

## フォルダの一覧

- `共通/`
  - 確定した語: `共通/数学DDD/確定した語.md`
  - 確定した語: `共通/製品構造/確定した語.md`
  - 裁定待ちの語: `共通/裁定待ちの語/` の下のクレートごとのフォルダ(blitz_app・blitz_assembly・blitz_asset_compiler・blitz_design・blitz_design_verification・blitz_engine・blitz_esca・blitz_file・blitz_game・blitz_game_rules・blitz_math・blitz_progress・blitz_render・blitz_terrain_bake・blitz_world_execution・xtask・文書)
- `描画/`
  - 確定した語: `描画/スケルタルアニメーション/確定した語.md`
  - 確定した語: `描画/描画/確定した語.md`
  - 確定した語: `描画/文字とUI/確定した語.md`
  - 裁定待ちの語: `描画/裁定待ちの語/` の下のクレートごとのフォルダ(blitz_app・blitz_appearance・blitz_chunk_editing_view・blitz_design・blitz_display・blitz_engine・blitz_game・blitz_render・blitz_running_world・blitz_scene_conversion・blitz_shader_spirv・blitz_terrain_bake・blitz_world_execution・xtask・文書)
- `物理/`
  - 確定した語: `物理/XPBD共通拘束基盤/確定した語.md`
  - 確定した語: `物理/キャラクターシミュレーション/確定した語.md`
  - 確定した語: `物理/世界の形と衝突/確定した語.md`
  - 確定した語: `物理/剛体/確定した語.md`
  - 裁定待ちの語: `物理/裁定待ちの語/` の下のクレートごとのフォルダ(blitz_app・blitz_collision・blitz_engine・blitz_running_world・blitz_sim・blitz_world_execution・文書)
- `ゲーム実行/`
  - 確定した語: `ゲーム実行/キャラクターの移動とカメラ/確定した語.md`
  - 確定した語: `ゲーム実行/ゲームEsca/確定した語.md`
  - 確定した語: `ゲーム実行/ゲームの操作の選択肢と入力の変換/確定した語.md`
  - 確定した語: `ゲーム実行/実行モデル/確定した語.md`
  - 確定した語: `ゲーム実行/時間の規律/確定した語.md`
  - 裁定待ちの語: `ゲーム実行/裁定待ちの語/` の下のクレートごとのフォルダ(blitz_app・blitz_app_dev・blitz_assembly・blitz_audio・blitz_audio_output・blitz_engine・blitz_esca・blitz_game・blitz_game_host・blitz_game_rules・blitz_game_rules_dll・blitz_person・blitz_rpg_conversation・blitz_running_world・blitz_world_execution・文書)
- `ECS/`
  - 確定した語: `ECS/ゲーム世界の個体と個体構成要素/確定した語.md`
  - 裁定待ちの語: `ECS/裁定待ちの語/` の下のクレートごとのフォルダ(blitz_ecs)
- `資産ストリーミング/`
  - 確定した語: `資産ストリーミング/オープンワールド/確定した語.md`
  - 確定した語: `資産ストリーミング/データ/確定した語.md`
  - 確定した語: `資産ストリーミング/部品と接合/確定した語.md`
  - 裁定待ちの語: `資産ストリーミング/裁定待ちの語/` の下のクレートごとのフォルダ(blitz_app・blitz_asset_compiler・blitz_assembly・blitz_running_world)
- `エディター/`
  - 確定した語: `エディター/エディターのパネルとウインドウ/確定した語.md`
  - 確定した語: `エディター/ゲーム制作/確定した語.md`
  - 確定した語: `エディター/ゲーム開発用エディター/確定した語.md`
  - 確定した語: `エディター/ネイティブ版エディターのパネルへ渡す内容と操作/確定した語.md`
  - 確定した語: `エディター/ネイティブ版エディターの地形の表示/確定した語.md`
  - 確定した語: `エディター/ネイティブ版エディターの筆と画面の自動テスト/確定した語.md`
  - 裁定待ちの語: `エディター/裁定待ちの語/` の下のクレートごとのフォルダ(blitz_assembled_look_export・blitz_chunk_editing_core・blitz_chunk_editing_view・blitz_component_behavior・blitz_editor・blitz_editor_core・blitz_editor_dev・blitz_editor_draw_bundle・blitz_editor_ui_catalog・blitz_editor_view・blitz_editor_web_core・blitz_form_version_json・blitz_game_catalog・blitz_game_catalog_export・blitz_game_derive・blitz_game_rules・blitz_person_editing_core・blitz_progress_editing_core・blitz_scene_conversion・blitz_spec_editing_core・blitz_spec_editing_web・blitz_story_editing_core・blitz_story_editing_web・blitz_timeline・editor_server・editor_web・scripts・xtask・文書)
- `開発基盤/`
  - 確定した語: `開発基盤/パスの宣言/確定した語.md`
  - 確定した語: `開発基盤/裁定待ちの語の一覧の生成/確定した語.md`
  - 確定した語: `開発基盤/設計の検証/確定した語.md`
  - 確定した語: `開発基盤/開発思想/確定した語.md`
  - 裁定待ちの語: `開発基盤/裁定待ちの語/` の下のクレートごとのフォルダ(blitz_app・blitz_chunk_editing_core・blitz_design・blitz_design_verification・blitz_dev_build_record・blitz_editor・blitz_editor_dev・blitz_engine・blitz_file・blitz_game_dll_loader・blitz_log・blitz_render・xtask・文書)
