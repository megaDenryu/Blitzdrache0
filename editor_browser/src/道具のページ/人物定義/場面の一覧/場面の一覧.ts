import { div, DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import { 全部のマスに合う場面を足すコマンド } from '../操作/index.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 文のラベル } from '../共通/文のラベル.ts'
import { 区画の枠のクラス } from '../共通/区画の枠.css.ts'
import { 場面の操作欄 } from './場面の操作欄.ts'
import { 場面の行の列 } from './場面の行の列.ts'
import { 一覧の見出しのクラス, 場面が無い案内のクラス, 案内の属性, 補足のクラス, 場面を足すボタンの並びのクラス } from './style.css.ts'

const 優先の説明 = '下の場面ほど優先する(同じマスに合う場面が2つ以上あれば、後の場面が選ばれる)'
const 足すボタンの説明 = '全部のマスに合う場面を、一覧の末尾へ足す。末尾なので、ほかの場面より優先する'
const 場面が無いときの案内 = '場面が1つも無い。「場面を足す」で、全部のマスに合う場面を足せる'

// 場面の一覧とは、右サイドバーに出す、場面の番号(1から)・居場所・覆うマスの数・誤りの印と理由の一覧のことである。
// 行を押すと、その場面を選ぶ。下の場面ほど優先するので、並べ替えが勝ち負けを変える。覆うマスの数は、素データのマスの数え上げであり、判定を自分で計算しない。
export class 場面の一覧 extends DivC {
    private readonly 行の列: 場面の行の列
    private readonly 操作欄: 場面の操作欄
    private readonly 場面が無い案内 = new 文のラベル({ class: 場面が無い案内のクラス })

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 区画の枠のクラス })
        this.行の列 = new 場面の行の列(状態)
        this.操作欄 = new 場面の操作欄(状態)
        this.childs([
            div({ class: 一覧の見出しのクラス, text: '場面の一覧' }),
            div({ class: 補足のクラス, text: 優先の説明 }),
            div({ class: 場面を足すボタンの並びのクラス }).childs([
                new 押せるボタン('場面を足す').onClick(() => this.足す()),
                div({ class: 補足のクラス, text: 足すボタンの説明 }),
            ]),
            this.場面が無い案内,
            this.操作欄,
            this.行の列,
        ])
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        const 場面が無い = 素データ.場面list.length === 0
        this.場面が無い案内.文を置く(場面が無い ? 場面が無いときの案内 : '')
        this.場面が無い案内.toggleAttribute(案内の属性.attribute, 場面が無い, 案内の属性.value.場面なし)
        this.操作欄.映す(素データ)
        this.行の列.映す(素データ)
    }

    private 足す(): void {
        const 素データ = this.状態.映した素データ()
        if (素データ !== undefined) this.状態.操作を渡す(全部のマスに合う場面を足すコマンド(素データ))
    }
}
