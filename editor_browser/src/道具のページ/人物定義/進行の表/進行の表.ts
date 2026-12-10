import { div, DivC } from 'sengen-ui'
import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 区画の枠のクラス } from '../共通/区画の枠.css.ts'
import { このマスの操作欄 } from './このマスの操作欄.ts'
import { 案内のクラス, 表なしの属性, 表の中身のクラス, 表の見出しのクラス } from './style.css.ts'
import { 章と時間帯の格子 } from './章と時間帯の格子.ts'
import { 表を出せない理由の文 } from './表を出せない理由.ts'
import { 文のラベル } from '../共通/文のラベル.ts'

// 進行の表とは、「会話」の表示の上に固定して出す、章×時間帯の表のことである。マスに、選ばれる場面の番号と場面ごとの色を出し、選んだ場面が合うマスを縁取る。
// どのマスでどの場面が選ばれるかは、素データが持つ。この部品は判定せず、映すだけである。進行の定義が無い・読めないときは、表の代わりに理由を出す。
export class 進行の表 extends DivC {
    private readonly 案内 = new 文のラベル({ class: 案内のクラス })
    private readonly 格子: 章と時間帯の格子
    private readonly 操作欄: このマスの操作欄

    constructor(private readonly 状態: 人物定義のページの状態) {
        super({ class: 区画の枠のクラス })
        this.格子 = new 章と時間帯の格子(状態)
        this.操作欄 = new このマスの操作欄(状態)
        this.childs([
            div({ class: 表の見出しのクラス, text: '章と時間帯の表(マスの数字は、そこで選ばれる場面)' }),
            this.案内,
            div({ class: 表の中身のクラス }).childs([this.操作欄, this.格子]),
        ])
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        const 理由 = 表を出せない理由の文(素データ.進行の表)
        this.案内.文を置く(理由)
        this.toggleAttribute(表なしの属性.attribute, 理由 !== '', 表なしの属性.value.表なし)
        if (理由 !== '') return
        this.格子.映す(素データ.進行の表, this.状態.選んでいる場面()?.番号, this.状態.選んでいるマス())
        this.操作欄.映す(素データ)
    }
}
