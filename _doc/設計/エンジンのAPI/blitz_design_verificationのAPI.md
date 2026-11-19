# blitz_design_verification の API

状態: 草案(今のコードの振る舞いをそのまま書いたもの。オーナー未承認)

この文書は、`blitz_design_verification` の `lib.rs` が再公開する API を使う側から見た説明書である。根拠: `crates/blitz_design_verification/src/lib.rs:52`。

概念の定義は `_doc/設計/設計オントロジー.md` の第6節(関係・宣言・定義の式・グラフ)、第7節(モデルと依存の向き)、第8節(命題とルール)、第9節(三値・証拠・網羅性)、第10節(状態遷移モデルと探索)を参照する。参照元: `crates/blitz_design_verification/src/lib.rs:11`。

## 1. 主な使い手が行う検証

`xtask` の設計の検証は、抽出したグラフと欠落から `構造の検証器` を作り、`命題の集合::check全件` の集計を読む。根拠: `xtask/src/設計の検証.rs:44`、`xtask/src/設計の検証.rs:65`。

呼び出し側は、命題が問う答えを弱める欠落・反証済み・未決定を別々に数え、検証した命題が0件の実行も不合格にする。根拠: `xtask/src/設計の検証/設計の検証の合否.rs:42`、`xtask/src/設計の検証/設計の検証の合否.rs:57`。

`blitz_esca` の経路の開閉のテストは、領域の探索から `有限全数の検証器` を作り、地図の外の経路を含む状態への到達可能性を否定した連言を検証する。根拠: `crates/blitz_esca/src/テストツール/仕様/経路の開閉の数え上げの仕様.rs:35`、`crates/blitz_esca/src/テストツール/仕様/経路の開閉の数え上げの仕様.rs:43`。

`blitz_esca` の旅のテストは、探索結果の `網羅性` と、`モデル` が返す到達可能な状態の一覧を読む。根拠: `crates/blitz_esca/src/テストツール/仕様/旅の数え上げの仕様.rs:25`、`crates/blitz_esca/src/テストツール/仕様/旅の数え上げの仕様.rs:31`。

## 2. 命題を組み、結果を読む

### 2.1 命題と項

`命題` は `原子`・`否定`・`連言`・`選言`・`含意`・`全称`・`存在` を受け取り、各組み立てメソッドは渡された式を保持する。根拠: `crates/blitz_design_verification/src/proposition.rs:28`、`crates/blitz_design_verification/src/proposition.rs:47`。

`非空の命題List::try_new`、`命題::try_連言を組む`、`命題::try_選言を組む` は、空の並びを `非空の命題Listの生成Error::並びが空である` で拒む。根拠: `crates/blitz_design_verification/src/proposition/nonempty.rs:32`、`crates/blitz_design_verification/src/proposition.rs:58`。

`非空の命題List::from先頭と残り` は先頭の後ろに残りを並べ、`一覧` と `件数` はその並びを読む。根拠: `crates/blitz_design_verification/src/proposition/nonempty.rs:40`。

`含意命題::new` は `前件` と `後件` を、`全称命題::new` と `存在命題::new` は `束縛`・`量化の対象集合`・`本体` を保持し、同名の読み取りメソッドで返す。根拠: `crates/blitz_design_verification/src/proposition/含意命題def.rs:16`、`crates/blitz_design_verification/src/proposition/全称命題def.rs:19`、`crates/blitz_design_verification/src/proposition/存在命題def.rs:19`。

`項::find束縛の割り当ての設計概念の識別用情報` は、項が `名指した概念` ならその識別用情報を返し、`束縛変数` なら割り当てから識別用情報を探し、未割り当てなら `None` を返す。根拠: `crates/blitz_design_verification/src/原子命題def.rs:49`、`crates/blitz_design_verification/src/原子命題def.rs:81`。

`束縛変数::new` は名前をそのまま保持し、`束縛の割り当て::empty` は空の割り当てを返す。根拠: `crates/blitz_design_verification/src/量化の語彙.rs:42`、`crates/blitz_design_verification/src/量化の語彙.rs:68`。

`束縛を1件足す` は元の割り当てを残したまま同名変数の対応を置き換え、`find束縛変数に当たる概念`・`当たっている概念一覧`・`to再現の材料` は対応先と名前を読む。根拠: `crates/blitz_design_verification/src/量化の語彙.rs:74`。

各原子命題の `new` は次の入力を保持し、読み取りメソッドと `表記` から入力を観測できる。根拠は各行に示す。

| 型 | 保持する入力と根拠 |
|---|---|
| `設計関係の有無命題` | `主語`・`結び付き方`・`目的語`。`crates/blitz_design_verification/src/原子命題def/設計関係の有無命題def.rs:19` |
| `設計関係の経路の有無命題` | `主語`・`結び付き方`・`目的語`。`crates/blitz_design_verification/src/原子命題def/設計関係の経路の有無命題def.rs:19` |
| `プリミティブな関係の有無命題` | `主語`・`種類`・`目的語`。`crates/blitz_design_verification/src/原子命題def/プリミティブな関係の有無命題def.rs:18` |
| `プリミティブな関係の経路の有無命題` | `主語`・`種類`・`目的語`。`crates/blitz_design_verification/src/原子命題def/プリミティブな関係の経路の有無命題def.rs:18` |
| `マーカー保有命題` | `概念`・`マーカー名`。`crates/blitz_design_verification/src/原子命題def/マーカー保有命題def.rs:19` |
| `孤立命題` | `概念`。`crates/blitz_design_verification/src/原子命題def/孤立命題def.rs:15` |
| `発生命題` | `状態遷移`・`イベント`。`crates/blitz_design_verification/src/原子命題def/発生命題def.rs:16` |
| `状態遷移命題` | `前状態`・`入力`・`後状態`。`crates/blitz_design_verification/src/原子命題def/状態遷移命題def.rs:17` |
| `到達可能性命題` | `状態`。`crates/blitz_design_verification/src/原子命題def/到達可能性命題def.rs:15` |

`原子命題` は表の9型を同名の選択肢で受け取り、`振る舞いの原子命題か` は `発生命題`・`状態遷移命題`・`到達可能性命題` だけに真を返す。根拠: `crates/blitz_design_verification/src/原子命題def.rs:58`、`crates/blitz_design_verification/src/原子命題def.rs:99`。

### 2.2 三値と量化

`命題の検証器::check命題` は `検証結果::証明済み(証拠)`・`反証済み(反例)`・`未決定(未決定の理由)` のどれかを返す。根拠: `crates/blitz_design_verification/src/verifier.rs:31`、`crates/blitz_design_verification/src/evidence.rs:30`。

`結合を解く工程::new` は `原子と量化の対象集合の解き手` を借り、`命題を解く` は空の割り当てから評価を始め、原子の評価・対象の列挙・証拠の方式をその解き手へ問い合わせる。根拠: `crates/blitz_design_verification/src/verifier/combination.rs:21`、`crates/blitz_design_verification/src/verifier.rs:37`。

否定の評価と `検証結果::否定へ反転する` は証明済みと反証済みを交換し、未決定の理由を保つ。根拠: `crates/blitz_design_verification/src/verifier/combination.rs:33`、`crates/blitz_design_verification/src/verifier/三値の論理.rs:24`。

連言の評価は反証済み、未決定、全項成立の順に結果を選び、選言の評価は証明済み、未決定、全項反証の順に結果を選ぶ。根拠: `crates/blitz_design_verification/src/verifier/三値の論理.rs:51`、`crates/blitz_design_verification/src/verifier/三値の論理.rs:62`。選言が全項反証のとき、反例は再現の材料を持たず、説明に項の数と各項の結果の表記を持つ。根拠: `crates/blitz_design_verification/src/verifier/三値の論理.rs:68`、`crates/blitz_design_verification/src/verifier/三値の論理.rs:78`。

含意の評価と `calc前件だけで含意が決まる結果` は、前件が反証済みなら証明済み、未決定なら未決定とし、前件が証明済みのときだけ後件の結果を使う。根拠: `crates/blitz_design_verification/src/verifier/三値の論理.rs:35`、`crates/blitz_design_verification/src/verifier/combination.rs:50`。

`列挙した対象::new` は `呼び名`・`参照一覧`・`網羅性` を保持し、同名のメソッドは渡された値を返す。根拠: `crates/blitz_design_verification/src/verifier.rs:58`。

全称の評価は、対象0件なら未決定、反例があれば反証済み、残る未決定があれば未決定、全件成立なら網羅性に従う結果を返す。根拠: `crates/blitz_design_verification/src/verifier/量化の判定.rs:47`。

存在の評価は、実例があれば証明済み、実例が無く未決定があれば未決定、全件反証または対象0件なら網羅性に従う結果を返す。根拠: `crates/blitz_design_verification/src/verifier/量化の判定.rs:62`。

量化の評価は、`網羅性` が全件でないとき、全称の全件成立と存在の実例の不在を `未決定の理由::探索の範囲では反例が無い` にし、見た件数と網羅性の説明を残す。根拠: `crates/blitz_design_verification/src/verifier/量化の判定.rs:78`。

全称の反例は割り当てと本体の反例の再現材料を併せ、存在の証拠は実例の割り当てと列挙件数を説明に残す。根拠: `crates/blitz_design_verification/src/verifier/量化の判定.rs:90`、`crates/blitz_design_verification/src/verifier/量化の判定/証拠の組み立て.rs:28`。

### 2.3 証拠と集計

`証拠::new` は `方式`・`見た対象の件数`・`説明` を、`反例::new` は `方式`・`説明`・`再現の材料` を保持し、同名の読み取りメソッドで返す。根拠: `crates/blitz_design_verification/src/evidence/証拠def.rs:15`、`crates/blitz_design_verification/src/evidence/反例def.rs:15`。

`検証結果::証明済みか` と `反証済みか` は該当する選択肢だけに真を返し、`反証済みの再現の材料` は反証済み以外では空の並びを返し、`表記` は結果と説明または未決定の理由を返す。根拠: `crates/blitz_design_verification/src/evidence.rs:91`。

`検証の方式` の選択肢は方式の値であり、`記号実行` や `充足可能性判定` の値が在っても、このクレートが公開する具体の検証器は `構造の検証器` と `有限全数の検証器` である。根拠: `crates/blitz_design_verification/src/evidence.rs:70`、`crates/blitz_design_verification/src/lib.rs:57`、`crates/blitz_design_verification/src/lib.rs:67`。

`命題名::new` は空白や空文字列を検査せず名前を保持し、`名前付きの命題::new` と `命題の集合::new` は渡された名前と命題を保持する。根拠: `crates/blitz_design_verification/src/specification/命題名def.rs:11`、`crates/blitz_design_verification/src/specification.rs:40`、`crates/blitz_design_verification/src/specification.rs:57`。

`命題の集合::check全件` は命題を並び順に検証し、`検証の集計` は証明済みの件数、反証済みの名前と反例、未決定の名前と理由を返し、空の集合では3つの件数を0にする。根拠: `crates/blitz_design_verification/src/specification.rs:72`、`crates/blitz_design_verification/src/specification.rs:81`。

## 3. 設計関係グラフを検証する

### 3.1 識別と組み立て

`設計概念の識別子` の比較は名前空間・モジュールパス・所有者の並び・名前を使い、`設計概念の識別用情報` の比較はさらに `設計概念Kind` を使う。根拠: `crates/blitz_design_verification/src/設計概念/設計概念の識別子def.rs:28`、`crates/blitz_design_verification/src/設計概念/設計概念の識別用情報def.rs:23`。

`Rustの項目Kind` を受け取る生成は、型とトレイトを `設計概念の名前空間::Rustの型の名前空間`、処理を `Rustの値の名前空間` に合わせ、実行時用の生成は `実行時のドメイン概念` の名前空間と種類を使う。根拠: `crates/blitz_design_verification/src/設計概念/設計概念の識別用情報def.rs:32`、`crates/blitz_design_verification/src/設計概念/設計概念の識別子def.rs:56`。

`設計概念ノード` の各生成メソッドは識別用情報を保持し、`参照を組む` はそのコピー、`参照を貸す`・`識別子`・`種類` はその内容を返す。根拠: `crates/blitz_design_verification/src/設計概念.rs:74`、`crates/blitz_design_verification/src/設計概念.rs:105`。

`所有者を添える` は所有者の並びを置き換え、`表記` は空でないモジュールパス・所有者・名前を `::` で繋ぎ、`rustの項目でありながら定義をたどれていないか` は実行時用以外でモジュールパスが空のときだけ真を返す。根拠: `crates/blitz_design_verification/src/設計概念/設計概念の識別子def.rs:51`、`crates/blitz_design_verification/src/設計概念/設計概念の識別子def.rs:101`。

`設計関係グラフ::組み立てる` は、同じ識別子と同じ種類のノードを最初の出現順で1件へまとめ、同じ識別子で種類が違うノードを残して `同一性の衝突` に数える。根拠: `crates/blitz_design_verification/src/設計関係グラフdef.rs:90`、`crates/blitz_design_verification/src/設計関係グラフdef/概念の重複の除去.rs:18`。

グラフの組み立ては、識別子と種類が一致するノードを持たないエッジ・マーカーの実装・上位トレイトの宣言を除き(設計解釈マーカーの一覧は除かない)、欠けた端点を `ノードが無い端点一覧` に重複なく残す。根拠: `crates/blitz_design_verification/src/設計関係グラフdef.rs:91`、`crates/blitz_design_verification/src/各型に付いているマーカーの一覧def/設計解釈マーカーの宣言.rs:64`。

`組み立てた設計関係グラフと同一性の衝突` はグラフと衝突一覧を別々に返し、`グラフを取り出す` は衝突一覧を引き継がない(判断1)。根拠: `crates/blitz_design_verification/src/設計関係グラフdef.rs:59`。

`同一性の衝突` は `識別子`・`先に現れた種類`・`後から現れた種類` を返す。根拠: `crates/blitz_design_verification/src/設計関係グラフdef/同一性の衝突def.rs:24`。

`設計関係エッジ::new` と `プリミティブな関係エッジ::new` は主語・関係の種類・目的語・出どころ・根拠を保持し、各読み取りメソッドは渡された値を返す。根拠: `crates/blitz_design_verification/src/設計関係def.rs:119`、`crates/blitz_design_verification/src/設計関係def/プリミティブな関係def.rs:45`。

`設計関係の結び付き方::最小語彙` は `識別する` と、`関数の引数と戻り値の役目` の4種類を包んだ値の、計5件を返し、`プリミティブな関係Kind::全部` は `保持する` だけを返す。根拠: `crates/blitz_design_verification/src/設計関係def.rs:75`、`crates/blitz_design_verification/src/設計関係def/関数の引数と戻り値の役目def.rs:28`、`crates/blitz_design_verification/src/設計関係def/プリミティブな関係def.rs:31`。

`抽出の出どころ::new` はパス・行番号・`抽出元の構文` を、`宣言の出どころ::new` はパス・行番号を、`導出の根拠::new` は規則の名前と宣言の出どころの並びを保持し、読み取りメソッドで返す。根拠: `crates/blitz_design_verification/src/設計関係def.rs:97`、`crates/blitz_design_verification/src/各型に付いているマーカーの一覧def/設計解釈マーカーの宣言/宣言の出どころdef.rs:15`、`crates/blitz_design_verification/src/設計関係def/導出の根拠def.rs:17`。

### 3.2 関係とマーカーの問い合わせ

`概念一覧` と `ノードList::全件` はノードを、`関係一覧` は設計関係を、`プリミティブな関係List::全件` はプリミティブな関係を返し、`ノードList::在るか` は識別用情報全体で一致を調べる。根拠: `crates/blitz_design_verification/src/設計関係グラフdef.rs:118`、`crates/blitz_design_verification/src/設計関係グラフdef/ノードの問い.rs:30`、`crates/blitz_design_verification/src/設計関係グラフdef/プリミティブな関係の問い.rs:24`。

グラフの `関係が在るか` と `プリミティブな関係List::在るか` は指定した主語・種類・目的語のエッジだけを調べ、`目的語一覧`・`主語一覧`・`出るエッジの目的語一覧` は、該当するエッジ1本ごとにその目的語(主語)を並べ、重複を除かない。根拠: `crates/blitz_design_verification/src/設計関係グラフdef/設計関係の問い.rs:9`、`crates/blitz_design_verification/src/設計関係グラフdef/設計関係の問い.rs:14`、`crates/blitz_design_verification/src/設計関係グラフdef/設計関係の問い.rs:19`、`crates/blitz_design_verification/src/設計関係グラフdef/プリミティブな関係の問い.rs:29`、`crates/blitz_design_verification/src/設計関係グラフdef/プリミティブな関係の問い.rs:39`。

`経路が在るか` は指定した結び付き方の集合を、`プリミティブな関係の経路が在るか` は指定した種類を辿り、1本以上のエッジで目的語へ達したとき `経路の答え::達する` を返す。根拠: `crates/blitz_design_verification/src/設計関係グラフdef/経路.rs:39`、`crates/blitz_design_verification/src/設計関係グラフdef/経路.rs:70`。

経路の問い合わせは、到達を確認できず、未探索の相方に出るエッジがあるとき `割れたノードで先を辿れない` を、それ以外では `達しない` を返し、`達するか` は `達する` だけに真を返す。根拠: `crates/blitz_design_verification/src/設計関係グラフdef/経路.rs:88`、`crates/blitz_design_verification/src/設計関係グラフdef/経路.rs:31`。

`ノードList::定義をたどれたかだけが違う同じ名前のノード一覧` は、種類・名前空間・名前・所有者が一致し、定義をたどれたかが異なる相方を返す。根拠: `crates/blitz_design_verification/src/設計関係グラフdef/ノードの問い.rs:47`。

`問う答えを持つ定義をたどれたかだけが違う同じ名前のノード` は、指定した種類のエッジに触れるかマーカーを持つ相方を返し、`設計関係へ1つも参加していないか` は設計関係のエッジへの参加だけを調べる。根拠: `crates/blitz_design_verification/src/設計関係グラフdef/ノードの問い.rs:69`、`crates/blitz_design_verification/src/設計関係グラフdef/ノードの問い.rs:84`。

`マーカーの実装::new` と `上位トレイトの宣言::new` は端点と出どころを保持し、`設計解釈マーカーの宣言の一覧::new` はマーカー・実装・上位トレイトの宣言の各並びを保持する。根拠: `crates/blitz_design_verification/src/各型に付いているマーカーの一覧def/設計解釈マーカーの宣言/マーカーの実装と上位トレイトの宣言def.rs:26`、`crates/blitz_design_verification/src/各型に付いているマーカーの一覧def/設計解釈マーカーの宣言.rs:34`。

グラフの `各型に付いているマーカーの一覧を貸す` が返す一覧は、宣言された設計解釈マーカーだけを上位へ辿り、標準トレイトを閉包へ加えない。根拠: `crates/blitz_design_verification/src/設計関係グラフdef.rs:111`、`crates/blitz_design_verification/src/各型に付いているマーカーの一覧def.rs:36`。

`各型に付いているマーカーの一覧` は、概念のマーカー、マーカーを含むか、同じ名前のマーカーを持つ概念、同じ名前の設計解釈マーカー、宣言の端点に現れるかを返し、未登録の概念のマーカーは空になる。根拠: `crates/blitz_design_verification/src/各型に付いているマーカーの一覧def.rs:76`。

### 3.3 構造の検証で断定できる条件

`構造の検証器::new` はグラフを借り、渡された欠落にグラフの端点の欠落を加え、`check命題` は共通の結合の評価を使う。根拠: `crates/blitz_design_verification/src/verifier/構造の検証.rs:34`、`crates/blitz_design_verification/src/verifier/構造の検証.rs:67`。

構造の検証は表の前6型の原子を扱い、振る舞いの原子を未決定にし、未割り当ての変数・定義をたどれない識別用情報・グラフに無い概念への問いも未決定にする。根拠: `crates/blitz_design_verification/src/verifier/構造の検証/原子命題の問い.rs:30`、`crates/blitz_design_verification/src/verifier/構造の検証/原子命題の問い/項とマーカー名からノードを求める.rs:20`。

マーカーの問いは、主語が型でない場合、名前が設計解釈マーカーでない場合、名前が複数のマーカーに当たる場合を未決定にする。根拠: `crates/blitz_design_verification/src/verifier/構造の検証/原子命題の問い.rs:71`、`crates/blitz_design_verification/src/verifier/構造の検証/原子命題の問い/項とマーカー名からノードを求める.rs:40`。

構造の検証は、見つかったエッジやマーカーをそのまま証拠に使い、不在に由来する結果だけを、問う答えを持つ相方や、その答えを弱める欠落があるとき未決定にする。根拠: `crates/blitz_design_verification/src/verifier/構造の検証/原子命題の問い.rs:59`、`crates/blitz_design_verification/src/verifier/構造の検証/原子命題の問い.rs:116`。

構造の列挙は `全ての設計概念`・`種類で絞った設計概念`・`マーカーを持つ設計概念`・`全ての設計関係の主語` を扱い、状態と状態遷移の列挙を未決定の理由で拒む。根拠: `crates/blitz_design_verification/src/verifier/構造の検証/量化の対象集合の列挙.rs:29`。

関係の主語の列挙は識別用情報全体で重複を除き、マーカーによる列挙は名前が未知なら拒み、名前が複数のマーカーに当たる場合は名前で対象を集める(判断4)。根拠: `crates/blitz_design_verification/src/verifier/構造の検証/量化の対象集合の列挙.rs:52`、`crates/blitz_design_verification/src/verifier/構造の検証/量化の対象集合の列挙.rs:64`。

`原子命題::問う答え一覧` は関係の種類または付いているマーカーを、孤立命題では全設計関係を、振る舞いの原子では空の並びを返す。根拠: `crates/blitz_design_verification/src/命題が問う答え.rs:18`。

`量化の対象集合::列挙が依る答え一覧` は全概念と種類による列挙では全答えを、マーカーによる列挙ではマーカーを、関係の主語ではその種類を返し、構造の列挙は該当する欠落があるとき全件を名乗らない。根拠: `crates/blitz_design_verification/src/命題が問う答え.rs:34`、`crates/blitz_design_verification/src/verifier/構造の検証/量化の対象集合の列挙.rs:18`。

`命題::問う答え一覧` と `命題の集合::問う答え一覧` は原子と列挙の依存を合わせ、最初の出現順で重複を除く。根拠: `crates/blitz_design_verification/src/命題が問う答え.rs:46`。

`落とした理由ごとの件数::new` は理由・件数・弱める答えを保持し、`設計関係の抽出漏れ::new` は0件の項目を除いて衝突の件数を全答えの欠落として加える。根拠: `crates/blitz_design_verification/src/設計関係の抽出漏れdef/落とした理由ごとの件数def.rs:16`、`crates/blitz_design_verification/src/設計関係の抽出漏れdef.rs:51`。

`設計関係の抽出漏れ` は有無・合計件数・指定した答えを弱める件数と説明を返し、1項目が指定した答えの複数種類を弱めても、その項目の件数を1回だけ足す。根拠: `crates/blitz_design_verification/src/設計関係の抽出漏れdef.rs:64`、`crates/blitz_design_verification/src/設計関係の抽出漏れdef/落とした理由ごとの件数def.rs:38`。

`欠落が弱める答え::全部` は設計関係5種類・プリミティブな関係・付いているマーカーを返し、`from規則の頭` は導く関係と同じ種類の答えへ変換する。根拠: `crates/blitz_design_verification/src/欠落が弱める答えdef.rs:23`。

## 4. 宣言から関係を導く

`プリミティブな宣言` は型の定義・フィールドの型の表記・エンティティの識別子の関連型・関数の役割の宣言を受け取り、追加・並びの置き換え・読み取り・併合を行う。根拠: `crates/blitz_design_verification/src/導出/プリミティブな宣言def.rs:30`、`crates/blitz_design_verification/src/導出/プリミティブな宣言def.rs:64`。

`型の定義`・`フィールドの型の表記の宣言`・`エンティティの識別子の関連型の宣言`・`関数の役割の宣言` の `new` は、それぞれ型、持ち主と表記、エンティティと表記、処理と役割と型引数の表記一覧を出どころとともに保持する。根拠: `crates/blitz_design_verification/src/導出/プリミティブな宣言def/型についての宣言def.rs:33`、`crates/blitz_design_verification/src/導出/プリミティブな宣言def/関数の役割の宣言def.rs:18`。

`型の表記::new` は原文と有効な型引数名を保持し、`宣言が立てる概念一覧` は関数の役割の処理と型の定義のノードを返す。根拠: `crates/blitz_design_verification/src/導出/プリミティブな宣言def.rs:39`、`crates/blitz_design_verification/src/導出/プリミティブな宣言def.rs:138`。

`定義の式::設計の関係とプリミティブな関係の定義` は第6.5節に対応する規則一覧を返し、`規則一覧` から `導出の規則` の `名前`・`頭`・`本体`・`構文` を読める。根拠: `crates/blitz_design_verification/src/導出/定義の式の規則一覧.rs:47`、`crates/blitz_design_verification/src/導出/定義の式の規則一覧.rs:93`。

`定義の式::評価する` は宣言・マーカーの宣言・`型の名前の定義の探索` を受け、`導出の結果` の `端点の概念一覧`・`設計関係一覧`・`プリミティブな関係一覧`・`欠け一覧` を返す。根拠: `crates/blitz_design_verification/src/導出/評価.rs:30`、`crates/blitz_design_verification/src/導出/導出の結果def.rs:105`。

導いた関係は、使った最後の宣言の出どころと、規則名および使った宣言の並びを根拠として返す。根拠: `crates/blitz_design_verification/src/導出/導出の結果def.rs:135`。

`導出の規則::new` は `導く関係` と `本体の原子` の並びをそのまま保持し、`宣言の原子` はフィールド・関連型・役割の型引数を選び、`概念の変数` は主語・目的語・経由する概念を指定する。根拠: `crates/blitz_design_verification/src/導出/定義の式の規則一覧.rs:93`、`crates/blitz_design_verification/src/導出/規則の本体の原子.rs:17`。

`関数の役割::全部の一覧` は10役割を返し、`型引数の数を受け取れるか` は役割ごとの件数を検査し、`M状態遷移関数` だけは6件と7件を受け入れる。根拠: `crates/blitz_design_verification/src/導出/関数の役割def.rs:36`、`crates/blitz_design_verification/src/導出/関数の役割def.rs:68`。

評価は型引数の件数が合わない宣言から関係を導かず、適用する規則ごとに `導出の欠落の理由::役割の型引数の数が合わない` を返す。根拠: `crates/blitz_design_verification/src/導出/役割の宣言の選び方.rs:16`。

`型の表記を読む` は参照・寿命・可変参照と `Vec`・`Option`・`Box`・`BTreeSet`・`Arc` の包みを除いて中身を読み、`Arc` の修飾だけを標準の表記に制限する(判断5)。根拠: `crates/blitz_design_verification/src/導出/型の表記の読み方.rs:48`、`crates/blitz_design_verification/src/導出/型の表記の読み方.rs:60`、`crates/blitz_design_verification/src/導出/型の表記の読み方.rs:125`。

`標準の共有の包みの表記か` は空白を除いた `Arc`・`std::sync::Arc`・`alloc::sync::Arc` だけに真を返す。根拠: `crates/blitz_design_verification/src/導出/型の表記の読み方.rs:32`、`crates/blitz_design_verification/src/導出/型の表記の読み方.rs:83`。

型の表記の読み取りは、一覧にある数値・真偽・文字列を `プリミティブである` に、修飾された `Infallible` と単一の識別子を型引数に持つ標準の `PhantomData` を `値を持たない型である` にする。根拠: `crates/blitz_design_verification/src/導出/型の表記の読み方.rs:23`、`crates/blitz_design_verification/src/導出/型の表記の読み方.rs:53`、`crates/blitz_design_verification/src/導出/型の表記の読み方.rs:107`。

`フレーム型::一覧` は座標系1つの15型と座標系2つの2型を返し、`表記が名指す型::フレーム型として読む` は必要な数の識別子を受け入れ、`定義を探す名前` と座標系を含む `同一性の名前` を別々に返す。根拠: `crates/blitz_design_verification/src/導出/表記が名指す型def.rs:18`、`crates/blitz_design_verification/src/導出/表記が名指す型def.rs:79`。

読み取りは、未対応の総称の型・不正な座標系の並び・残ったパスの修飾・配列等を `型の表記の読み取り::保証範囲の外` にし、`型の表記の読み取りError` は種別と説明を返す。根拠: `crates/blitz_design_verification/src/導出/型の表記の読み方.rs:89`、`crates/blitz_design_verification/src/導出/型の表記を読めない理由def.rs:35`。

評価は、原文を読めない場合や有効な型引数名に当たる場合に欠けを返し、定義を探せない場合にはモジュールパスが空の型を残すと同時に欠けを返す。根拠: `crates/blitz_design_verification/src/導出/名指す型の読み取り.rs:24`。

`導出の欠落` は出どころ・理由・導けなかった関係を返し、定義を探せなかった理由の `名指せなかった変数の位置` は、その変数を後の原子が使うなら `本体の途中`、使わないなら `頭の端点` になる。根拠: `crates/blitz_design_verification/src/導出/導出の結果def.rs:76`、`crates/blitz_design_verification/src/導出/名指す型の読み取り.rs:60`。

`読めなかった宣言が弱める答え一覧` は `読めなかった宣言Kind` を読む規則の頭から答えを集め、マーカーの宣言を落とした場合には付いているマーカーも加える。根拠: `crates/blitz_design_verification/src/導出/読めなかった宣言が弱める答え.rs:27`。

## 5. 実物の状態遷移を探索する

`有限に数え上げられる領域` の実装は、状態・コマンド・出来事・状態の識別用情報の型、初期状態とコマンドの数え上げ、状態遷移1回の帰結、各値と規則の名指しを提供する。根拠: `crates/blitz_design_verification/src/domain.rs:34`。

`数え上げ` は `全件` または `連続量を含む標本` を受け取り、`試す値一覧` は値を、`連続量の説明` は標本の場合だけ説明を返す。根拠: `crates/blitz_design_verification/src/domain.rs:74`、`crates/blitz_design_verification/src/domain.rs:107`。

`探索が組んだ状態遷移モデルと網羅性::try_from領域の探索` は初期状態から探索し、初めて見た状態ごとに領域のコマンドを数え上げ、`一回の状態遷移を行う` の成功と失敗をモデルへ残す。根拠: `crates/blitz_design_verification/src/domain/exploration.rs:84`、`crates/blitz_design_verification/src/domain/exploration/幅優先の探索def.rs:85`。

探索は、`状態遷移の帰結::失敗` の `元の状態` が入力状態と等しくないとき、モデルの代わりに `状態遷移失敗結果の元の状態の確認Error` を返し、`食い違った状態遷移一覧` から該当する識別子を読める。根拠: `crates/blitz_design_verification/src/domain/exploration/幅優先の探索def.rs:77`、`crates/blitz_design_verification/src/domain/exploration/元の状態の食い違い.rs:31`、`crates/blitz_design_verification/src/domain/exploration/元の状態の食い違い.rs:50`。

`探索の上限::new` は状態の件数を受け、既定値は10,000件であり、探索は次の状態を処理する前に控えた代表の件数が上限を超えていると打ち切る(判断6)。根拠: `crates/blitz_design_verification/src/domain/exploration.rs:27`、`crates/blitz_design_verification/src/domain/exploration.rs:65`、`crates/blitz_design_verification/src/domain/exploration/幅優先の探索def.rs:65`。

探索は、同じ状態の識別用情報へ等しくない状態が現れた場合に後の状態を辿らず名前を残し、同じ名指しへ等しくない状態・コマンド・出来事が現れた場合にも表記を残す。根拠: `crates/blitz_design_verification/src/domain/exploration/辿る状態の台帳def.rs:32`、`crates/blitz_design_verification/src/domain/exploration/名指しの台帳def.rs:42`。

探索の網羅性は、識別用情報の衝突、名指しの衝突、上限の打ち切り、連続量の標本、全件の順に優先し、初期状態とコマンドの標本の説明を同じ判定へ集める。根拠: `crates/blitz_design_verification/src/domain/exploration/数え上げの網羅性の根拠def.rs:58`、`crates/blitz_design_verification/src/domain/exploration/幅優先の探索def.rs:42`、`crates/blitz_design_verification/src/domain/exploration/幅優先の探索def.rs:86`。

`数え上げの網羅性::全件を数え上げたか` は `全件を数え上げた` だけに真を返し、`表記` は全件・抽出の欠落・標本・打ち切り・2種類の衝突の区別と説明を返す。根拠: `crates/blitz_design_verification/src/coverage.rs:13`、`crates/blitz_design_verification/src/coverage.rs:45`。

`探索が組んだ状態遷移モデルと網羅性::new` は任意のモデルと網羅性を検査せず保持し、`モデル`・`網羅性`・`モデルと網羅性へ分ける` で返す(判断2)。根拠: `crates/blitz_design_verification/src/domain/exploration.rs:43`。

### 5.1 モデルと到達可能性

`状態遷移の識別子::from前状態と入力` は前状態と入力の識別用情報を保持し、`設計概念の識別用情報として表す` は種類・名前空間・所有者も区別する識別用情報を返す。根拠: `crates/blitz_design_verification/src/状態遷移モデルdef/状態遷移の識別子def.rs:25`、`crates/blitz_design_verification/src/状態遷移モデルdef/状態遷移の識別子def.rs:40`、`crates/blitz_design_verification/src/設計概念/設計概念の識別用情報def.rs:88`。

`状態遷移の材料::new` は識別子と規則を保持し、`状態遷移::from後状態と出来事一覧` は成功の値を、`from失敗` は前状態と同じ後状態・空の出来事一覧・指定した失敗を保持する。根拠: `crates/blitz_design_verification/src/状態遷移モデルdef/状態遷移def.rs:32`、`crates/blitz_design_verification/src/状態遷移モデルdef/状態遷移def.rs:49`。

`状態遷移` の各読み取りメソッドは前状態・入力・規則・後状態・出来事・失敗を返し、`その出来事を生成したか` は出来事の識別用情報全体で一致を調べる。根拠: `crates/blitz_design_verification/src/状態遷移モデルdef/状態遷移def.rs:67`。

`状態遷移モデル::new` は初期状態一覧と状態遷移一覧をそのまま保持し、`到達可能な状態一覧を組む` は初期状態から後状態を辿り、`到達可能な状態遷移一覧` は前状態が到達可能な項目を返す。根拠: `crates/blitz_design_verification/src/状態遷移モデルdef.rs:29`、`crates/blitz_design_verification/src/状態遷移モデルdef/到達可能な状態一覧def.rs:20`。

`到達可能な状態List` は `含むか`・`件数`・`到達順の一覧` を返し、`find項の状態遷移` は識別子の識別用情報が一致する最初の状態遷移を返す。根拠: `crates/blitz_design_verification/src/状態遷移モデルdef/到達可能な状態一覧def.rs:36`、`crates/blitz_design_verification/src/状態遷移モデルdef.rs:55`。

### 5.2 有限全数の検証

`有限全数の検証器::new` は探索結果のモデルと網羅性を受け取り、`状態遷移モデル` と `網羅性` で読み出せる。根拠: `crates/blitz_design_verification/src/有限全数の検証器def.rs:44`。

有限全数の列挙は到達可能な状態と到達可能な状態遷移だけを扱い、100,000件を超える対象を `未決定の理由::有限に列挙できない` で拒み、構造の対象集合も拒む。根拠: `crates/blitz_design_verification/src/有限全数の検証器def.rs:33`、`crates/blitz_design_verification/src/有限全数の検証器def/原子と量化の対象集合の解き手の実装.rs:51`。

`発生命題` の評価は項が名指す状態遷移をモデル全体から探し、生成した出来事の有無で証明済みか反証済みを返し、状態遷移が無ければ未決定を返す。根拠: `crates/blitz_design_verification/src/有限全数の検証器def/原子と量化の対象集合の解き手の実装.rs:18`、`crates/blitz_design_verification/src/有限全数の検証器def/振る舞いの原子命題の答え.rs:16`。

`状態遷移命題` の評価は、割り当ての中で最初にモデルの状態遷移と一致した項目を対象にし、指定した前状態・入力・後状態の一致を調べ、割り当てに状態遷移が無ければ未決定にする(判断3)。根拠: `crates/blitz_design_verification/src/有限全数の検証器def.rs:62`、`crates/blitz_design_verification/src/有限全数の検証器def/原子と量化の対象集合の解き手の実装.rs:28`、`crates/blitz_design_verification/src/有限全数の検証器def/振る舞いの原子命題の答え.rs:38`。

`到達可能性命題` の評価は、対象に到達すれば証明済み、到達せず網羅性が全件なら反証済み、全件でなければ未決定を返す。根拠: `crates/blitz_design_verification/src/有限全数の検証器def/振る舞いの原子命題の答え.rs:58`。

有限全数の評価は、構造の原子や未割り当ての変数を未決定にし、量化では第2.2節の共通の評価を使う。根拠: `crates/blitz_design_verification/src/有限全数の検証器def/原子と量化の対象集合の解き手の実装.rs:45`、`crates/blitz_design_verification/src/有限全数の検証器def/原子と量化の対象集合の解き手の実装.rs:65`、`crates/blitz_design_verification/src/有限全数の検証器def/原子と量化の対象集合の解き手の実装.rs:83`。

## 6. ルールから結論を導く

`設計ルール::new` は名前と命題を保持し、`名前` と `命題` を返す。根拠: `crates/blitz_design_verification/src/ルールdef.rs:40`。

`結論を導くためのルール::new` は名前・非空の前提・結論を保持し、`前提から結論を導出する` は前提を順に検証して、全て証明済みなら結論の証拠を `検証の方式::推論` として返す。根拠: `crates/blitz_design_verification/src/ルールdef.rs:58`、`crates/blitz_design_verification/src/ルールdef.rs:76`、`crates/blitz_design_verification/src/ルールdef.rs:104`。

同メソッドは結論自体を検証せず、前提が反証済みでも未決定でも `結論を導くためのルールの前提を証明できない` を返し、説明で両者を区別する。根拠: `crates/blitz_design_verification/src/ルールdef.rs:76`、`crates/blitz_design_verification/src/ルールdef.rs:89`。

`排他から不発生を導くためのルール` は、全称の本体が含意で、その後件が全称の変数における指定した一方の発生である場合だけ、後件を他方の不発生へ置き換え、それ以外では `None` を返す。根拠: `crates/blitz_design_verification/src/ルールdef/排他から不発生を導くためのルールdef.rs:26`。

`他方の不発生を組む` は指定した項における他方の発生を否定し、`to結論を導くためのルール` は元の命題1件を前提にしたルールを返す。根拠: `crates/blitz_design_verification/src/ルールdef/排他から不発生を導くためのルールdef.rs:50`。

## 判断事項

### 判断1. 同一性の衝突を欠落へ渡す責任が呼び出し側に残る

現在の組み立て結果は衝突一覧をグラフの外へ返し、`構造の検証器::new` は端点の欠落だけを自動で加えるため、呼び出し側が衝突一覧を捨てて欠落を `無い()` にすると、衝突だけでは不在の答えが弱まらない。根拠: `crates/blitz_design_verification/src/設計関係グラフdef.rs:54`、`crates/blitz_design_verification/src/設計関係グラフdef.rs:71`、`crates/blitz_design_verification/src/verifier/構造の検証.rs:34`。
問題は、第9節の衝突時の保護が呼び出し側の渡し忘れで外れることであり、推奨は、グラフか検証器へ渡す型が衝突を保持する形の検討である。根拠: `crates/blitz_design_verification/src/設計関係の抽出漏れdef.rs:51`。

### 判断2. 任意のモデルへ全件の網羅性を付けられる

現在の `探索が組んだ状態遷移モデルと網羅性::new` は手作業のモデルにも `全件を数え上げた` を付けられ、有限全数の検証器は渡された網羅性を使う。根拠: `crates/blitz_design_verification/src/domain/exploration.rs:43`、`crates/blitz_design_verification/src/有限全数の検証器def.rs:44`。
問題は、第10節の実物の状態遷移を呼ぶ探索を通さず証明済みを作れることであり、推奨は、任意のモデルを受ける生成を検証器自身のテスト専用にするか、呼び出し側の保証を要求する別の生成として明示することである。根拠: `crates/blitz_design_verification/src/テストツール/仕様/有限全数test準備/探索の結果.rs:8`。

### 判断3. 状態遷移命題の対象が暗黙の割り当て順で決まる

現在の `状態遷移命題` は対象の状態遷移を持たず、検証器は割り当てで最初に見つかった状態遷移を照合するため、名指した3項だけの問いは未決定になり、複数の状態遷移を量化すると選択が割り当て順に依る。根拠: `crates/blitz_design_verification/src/原子命題def/状態遷移命題def.rs:9`、`crates/blitz_design_verification/src/有限全数の検証器def.rs:62`、`crates/blitz_design_verification/src/有限全数の検証器def/原子と量化の対象集合の解き手の実装.rs:36`。
問題は、第8節の3項の問いだけから評価対象を読めないことであり、推奨は、対象の状態遷移を項で指定する形か、3項に合う状態遷移の有無を問う形の裁定である。根拠: `crates/blitz_design_verification/src/有限全数の検証器def/振る舞いの原子命題の答え.rs:38`。

### 判断4. 同じ名前のマーカーが複数あると原子と列挙で扱いが違う

現在の原子の評価はマーカー名が複数候補なら未決定にする一方、マーカーによる列挙は名前が一致するマーカーを持つ概念を集める。根拠: `crates/blitz_design_verification/src/verifier/構造の検証/原子命題の問い/項とマーカー名からノードを求める.rs:40`、`crates/blitz_design_verification/src/verifier/構造の検証/量化の対象集合の列挙.rs:52`、`crates/blitz_design_verification/src/各型に付いているマーカーの一覧def.rs:91`。
問題は、同じ名前の問いの一意性の扱いが揃わないことであり、推奨は、マーカーを識別用情報で指定するか、列挙にも一意性の検査を加えることである。根拠: `crates/blitz_design_verification/src/量化の語彙.rs:22`、`crates/blitz_design_verification/src/原子命題def/マーカー保有命題def.rs:12`。

### 判断5. Arc 以外の包みは別モジュールの同名型も剥がす

現在の読み取りは包みの最後の名前で判定し、修飾の制限を `Arc` だけに適用するため、別モジュールの `Vec`・`Option`・`Box`・`BTreeSet` も中身への関係として読む。根拠: `crates/blitz_design_verification/src/導出/型の表記の読み方.rs:29`、`crates/blitz_design_verification/src/導出/型の表記の読み方.rs:77`。
問題は、第6.5節が `Arc` だけを標準の表記に限ると書く(`_doc/設計/設計オントロジー.md:1013`)一方で、修飾された表記を欠けに数えるとも書いており(`_doc/設計/設計オントロジー.md:1016`)、`foo::Vec<T>` がどちらに当たるかを節が決めていないことであり、推奨は、他の包みにも標準の表記の制限を設けることである。根拠: `crates/blitz_design_verification/src/導出/型の表記の読み方.rs:112`。

### 判断6. 探索の上限は保存する状態数の厳密な上限ではない

現在の探索は、初期状態を全て取り込み、各状態の全コマンドを処理した後の次の処理開始時に代表の件数を検査するため、結果の状態数が指定した上限を超える場合がある。根拠: `crates/blitz_design_verification/src/domain/exploration/幅優先の探索def.rs:48`、`crates/blitz_design_verification/src/domain/exploration/幅優先の探索def.rs:65`、`crates/blitz_design_verification/src/domain/exploration/幅優先の探索def.rs:85`。
問題は、呼び出し側が件数をメモリ量の上限として読めないことであり、推奨は、上限を打ち切りの判定値と明示するか、新しい状態の受理時に制限する形を裁定することである。根拠: `crates/blitz_design_verification/src/domain/exploration.rs:65`。
