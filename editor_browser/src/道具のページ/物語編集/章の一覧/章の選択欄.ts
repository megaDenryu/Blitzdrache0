import { SelectC } from 'sengen-ui'
import type { 章の表示用の素データ } from '../../../生成/物語編集.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 章の見出し } from './章の見出し.ts'
import { 章の選択欄のクラス } from './style.css.ts'

// 章の選択欄とは、狭い画面で、章の見出しから1つを選ぶ選択欄のことである。選ぶと、その章を選んでいる章にする。
// 章の識別子と見出しの並びが変わったときだけ選択肢を作り直す(開いている選択肢と選んでいる値を、映し直しで壊さないため)。
export class 章の選択欄 extends SelectC {
    private 並びの今 = ''

    constructor(状態: 物語編集のページの状態) {
        super({ class: 章の選択欄のクラス })
        this.onSelectChange(() => 状態.章を選ぶ(this.getValue()))
    }

    映す(章List: readonly 章の表示用の素データ[], 選んでいる識別子: string | undefined): void {
        const 並び = JSON.stringify(章List.map((章) => [章.識別子, 章の見出し(章)]))
        if (並び !== this.並びの今) {
            this.並びの今 = 並び
            this.setOptions(章List.map((章) => ({ value: 章.識別子, text: 章の見出し(章) })))
        }
        if (選んでいる識別子 !== undefined && this.getValue() !== 選んでいる識別子) this.setValue(選んでいる識別子)
    }
}
