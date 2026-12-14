import { div, DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 見出し付きの一行欄 } from '../文字の欄/見出し付きの一行欄.ts'
import { 見出し付きの複数行欄 } from '../文字の欄/見出し付きの複数行欄.ts'
import { 文のラベル } from '../共通/文のラベル.ts'
import { 区画の枠のクラス } from '../共通/区画の枠.css.ts'
import { 条件の欄 } from './条件の欄.ts'
import { 場面が無い案内のクラス, 場面なしの属性, 設定の内容のクラス, 設定の見出しのクラス } from './style.css.ts'

const 場面が無いときの案内 = '場面が1つも無い。場面の一覧の「場面を足す」で足すと、ここで条件・居場所・様子を編集できる'
const 場面を選ぶ案内 = '場面を選ぶと、条件・居場所・様子を編集できる。表のマスか、場面の一覧の行を押して選ぶ'

// 場面の設定とは、右サイドバーに出す、選んでいる場面の条件・居場所・様子を編集する区画のことである。場面を選んでいないときと場面が1つも無いときは、次にすることを案内する。
// 居場所と様子は文字の欄であり、確定(blur と change)で送る。入力欄は場面が変わっても作り直さず、映すたびに今の場面の変更先を渡す。
export class 場面の設定 extends DivC {
    private readonly 案内 = new 文のラベル({ class: 場面が無い案内のクラス })
    private readonly 見出し = new 文のラベル({ class: 設定の見出しのクラス })
    private readonly 条件の欄: 条件の欄
    private readonly 居場所の欄: 見出し付きの一行欄
    private readonly 様子の欄: 見出し付きの複数行欄

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 区画の枠のクラス })
        this.条件の欄 = new 条件の欄(状態)
        this.居場所の欄 = new 見出し付きの一行欄(状態, '居場所', '場面の場所の名前。空にすると書かない')
        this.様子の欄 = new 見出し付きの複数行欄(状態, '様子', '場面の様子。空にすると書かない')
        this.childs([this.案内, div({ class: 設定の内容のクラス }).childs([this.見出し, this.条件の欄, this.居場所の欄, this.様子の欄])])
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        const 選択 = this.状態.選んでいる場面()
        this.toggleAttribute(場面なしの属性.attribute, 選択 === undefined, 場面なしの属性.value.場面なし)
        this.案内.文を置く(選択 !== undefined ? '' : 素データ.場面list.length === 0 ? 場面が無いときの案内 : 場面を選ぶ案内)
        if (選択 === undefined) return
        this.見出し.文を置く(`場面${選択.番号 + 1}の設定`)
        this.条件の欄.映す(選択.場面, 素データ.進行の表)
        this.居場所の欄.映す({ 種類: '場面の居場所', 番号: 選択.番号 })
        this.様子の欄.映す({ 種類: '場面の様子', 番号: 選択.番号 })
    }
}
