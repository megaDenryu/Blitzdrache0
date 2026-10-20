# 材料: blitz_app の説明書の照合(PR #251 の R4。2回目)

> この文書は、1回目の照合の指摘で Gemini が直した blitz_app の説明書を、Opus 5.5 のレビュー員が照らし直した報告のコピーである。元は作業ツリーの `_codex/R4_再照合.md` にあった。直した後にも、コードに無い名前と値が4か所残っていた。行番号は、そのときの版の行番号である。


> 書き手: Claude Code(照合を委ねられたレビュー員。Opus 5.5)。レビュー員はファイルを書く道具を持たないため、報告の本文を将軍が保存した。行番号は直す前の `_doc/設計/エンジンのAPI/blitz_appのAPI.md` の行。コードのパスは、断りが無ければ `crates/blitz_app/src/` からの相対。

## 0. 機械照合: 説明書の `--` の名前とコードの文字列の差

- 説明書にだけある: `--local-visibility-ambient-rate`、`--local-visibility-step-count`(L50)。コードのどこにも無い。
- コードにだけある(説明書が載せていない): `--sky` `--no-sky` `--no-auto-exposure` `--no-aerial-composite` `--sun-disk-off`(cli/時間帯のフラグ.rs:12-16)、`--no-ssao`(cli/起動設定への反映/flags.rs:30)、`--local-visibility-shape <形>` `--local-visibility-fixed <符号値>`(cli/起動設定への反映.rs:72-73)、`--auto-exposure-probe <赤,緑,青>`(同:26)、`--debug-cascade-bands` `--debug-shadow-loss` `--no-explicit-shadow-bands` `--reverse-draw-order`(flags.rs:23,29,38-39)、`--lod-crack-pair` `--lod-crack-missing`(起動設定への反映.rs:44-51)、`--cloth-xpbd-reference-below-floor`(同:31)、`--xpbd-method` `--xpbd-graph` `--xpbd-iterations` `--xpbd-steps` `--xpbd-points` `--xpbd-compare-steps`(cli/xpbd並列方式の計測の要求.rs:10-15)。

## 1. R4 の指摘ごとの判定

- 直った: 節1の #1〜#4・#6〜#9・#11・#13〜#15・#17、節2の全部、節3の全部(旧 J4 は消し、旧 J7 は L41・L85 で時点を正しく書いた)、節4の #1・#3・#4・#5・#8・#9・#10
- 直ったが抜けか不正確が残る: 節1 #5(L110 の理由の文。2-17)、#12(2-12)、#16(2-13)、節4 #2(2-12)
- 直したが新しく誤った: 節1 #10(2-6)、節4 #6(2-1〜2-4)、節4 #7(2-7〜2-10)

## 2. コードと食い違う文・根拠の無い文(重い順)

### 使い手が打つ名前や値がコードと違うもの

- 2-1 L50: `--local-visibility-ambient-rate`・`--local-visibility-step-count` はコードに無い。実在するのは `--no-ssao`(環境のみで描く。flags.rs:30、cli/局所可視性の設定.rs:24)・`--local-visibility-fixed <符号値>`(全画素の局所可視度を固定。局所可視性の設定.rs:31,55)・`--local-visibility-shape <形>`(合成深度を注入して局所可視度を CPU 正本と並べて出す検収。フレームダンプと同時に指定できない。cli/types/読み戻しの検証.rs:22、局所可視性の設定.rs:68-77)
- 2-2 L49: `--depth-prepass` の値は `none`・`near-or-equal`・`equal` の3つ(cli/depth_prepass_args.rs:15-17,22-26)。未指定は `none` と同じではなく、局所可視性補正を宣言した世界では方式を引き上げる(cli/types.rs:58)
- 2-3 L43: `--camera-nudge` の値は1つ `<メートル>` で、注視点と視点を X 方向へずらす(cli/配置の引数.rs:19,71-78)。3成分は `--global-offset` だけ。`--camera-pitch` は絶対値90度以下、`--camera-yaw` は絶対値360度以下(同:51-69)
- 2-4 L52: `--ibl-step-control <跨ぎ番号>` は起動モード `段差走査実行` を選ぶ引数(対照の走査)(cli/ibl_step_scan_args.rs:1,17-20、cli/types/launch_mode.rs:13)。`--ibl-step-scan` の値は `<最初の跨ぎ番号>,<跨ぎの件数>`(ibl_step_scan_args.rs:22-27)
- 2-5 L180: 生成台帳のファイル名は `generation_ledger.txt`(crates/blitz_engine/src/asset/実行時形式のファイルdef/実行時アセットの公開完了印def.rs:7)

### 振る舞いが違うもの

- 2-6 L190・L194: 歩くだけは重ねる表示内容を `None` で返す(世界実行def/game/歩くだけdef/ゲームの規則の実装.rs:96-99)。ゲームの画面を持つのはキツネの場所巡りだけ(キツネの場所巡りdef/ゲームの規則の実装.rs:50-57)
- 2-7 L228: `--report-auto-exposure` は、圧縮前の高ダイナミックレンジの画像から求めた CPU 正本のヒストグラムと目標補正段を、GPU のヒストグラムと露出状態と並べて出す。`--dump-hdr-frame` と一緒に指定する(cli/types/読み戻しの検証.rs:20,32)。探り色は別の引数 `--auto-exposure-probe <赤,緑,青>`(同:21,33、main.rs:64-67)
- 2-8 L232: `--indirect-probe <条件>` は値 `diffuse`・`specular-level`・`specular-face` を必ず取る(cli/遠方環境の検収条件の引数.rs:12-14)。派生表現へ解析入力を注入し、板ごとの期待と実測を並べて出す(読み戻しの検証.rs:19)
- 2-9 L227: `--report-sky-pixel <横,縦;横,縦...>` は値を必ず取り(cli/画面の画素の引数.rs:19-28)、フレームダンプとの併用が要る(読み戻しの検証.rs:4-5)
- 2-10 L213: 終了時の報告は reports/終了時の報告.rs:19-70 のもの(game・GPU時間・フレーム別GPU標本・パスの並び・大気のパス・メモリ・描画発行・キャスター距離・フレーム時間・個体区間・ストリーミング要約・実表示間隔)だけ。`--report-streaming` は事象のあったフレームごとに出す(reports/streaming.rs:1-12)。空の代表画素・自動露出・動きベクトル・時間再構成・クラスタ・`--indirect-probe`・`--dump-preceding-frame` は最終フレームの読み戻しで出す。`--dump-preceding-frame` は最終の1つ前を `<ベース名>_preceding` へ書き出す(読み戻しの検証.rs:27)
- 2-11 L85-86: `EventLoop::new` と `set_control_flow` が先で、`アプリ::try_new` が後(main.rs:69-72)。ウィンドウを作る前に失敗するという結論は正しい
- 2-12 L201-205: 平面板の計画は `terrain_origin`・名前で選ばれない `terrain_*`・どの名前にも当たらないシーン名でも使われ、リポジトリのシェーダーと生成物を書き換える(smoke/世界ごとの計画.rs:5-6,28-30)。世界の種別より先に、検証計画の引数・`--streaming`・`--object-count 2`・布の引数・`--dev-ui`・`--particles` が計画を決める(smoke/execution/描画機会の動作.rs:55-79,102-112)
- 2-13 L76-77: フレームダンプと排他なのは `--local-visibility-shape` だけ(cli/parse.rs:34)。空の代表画素・自動露出は逆にフレームダンプを要る。`--lod-crack-missing` を `--lod-crack-pair` より前に書くとエラー(起動設定への反映.rs:45-51)。フレーム組み立ての整合確認は `アプリ::try_new` の中(app/create.rs:21 → app/時間帯/wiring/起動設定からの組み立て.rs:25)
- 2-14 L147: レイキャストでなく、注視点から理想視点へ球を掃引し、遮蔽が消えた後は復帰の速さで理想距離へ戻す(crates/blitz_game/src/遮蔽と復帰.rs:1-8)
- 2-15 L146: カメラの系統と F4 の切替を持つのは `--game` を付けた起動だけ(世界実行def/遊ばない起動の世界実行def.rs:4)。フレーム数の決まった実行では切替を通さない(input/ゲーム操作の適用.rs:116-121)
- 2-16 L159・L161: 固定姿勢は段差走査も同じ(input/カメラ操作の適用の方式def.rs:145-150)。ゲームの操作入力もフレーム数の決まった実行ではゲームへ渡さないので、`--frames` と `fox_tour` では進行が動かず、検収は `fox_tour_scripted` を使う(input/ゲーム操作の適用.rs:105-112,124-129、世界実行def/game/操作の台本.rs:1-8)
- 2-17 L110: 蓄積は先に「上限の本数×基本刻み」へ切り詰められ(app/時間進行配線def/時間進行の構成値def.rs:35-49、accumulator.rs:213)、余りは基本刻み以下になる。1.0 への頭打ちは守りの処理にすぎない

### 低い重さ

- 2-18 L251: 関数が返すのは `起動要求`(cli/parse.rs:13)。テストツール.rs:5 の宣言も同じ食い違いを持つ
- 2-19 L22: XPBD 計測の引数名(`--xpbd-method` ほか6つ)が無い
- 2-20 L36: どの名前にも接頭辞にも当たらない文字列もシーン名として受け付け、どの設定も既定になる(シーンの選択/parse.rs:165-166)
- 2-21 L141: 周期の計算の前に、刻みが見た世界の形の版を記録する(世界実行def/世界実行の入口の実装.rs:56-62)。今の2つのゲームは周期を持たない

## 3. 判断事項 J1〜J5

J1・J2・J3・J5 は事実。J2 には、報告だけの要求を選んだ起動が残りの引数を読まないこと(報告だけの要求.rs:1-6)も同じ種類の無視として足せる。J4 は事実だが「大域Z座標」は誤りで、局所の `位置` の Z 成分(crates/blitz_engine/src/camera.rs:106-107)。

## 4. 確かめていないこと

- L177 の地形詳細段の割り当ての詳細、L206 の各画素判定の中身、L176 の束の登録と解除の順序の細部

## 5. 判定: B(少し直せばよい)

直した後は、説明書の `--` の名前と、値を取る引数の値を、もう1回コードの文字列と突き合わせてからオーナーへ出す。
