import { SelectC } from 'sengen-ui'
import type { 登場人物の表示用の素データ } from '../../../../生成/物語編集.ts'
import type { 物語編集のページの状態 } from '../../ページの状態/index.ts'
import type { 本文の操作係 } from '../本文の操作係.ts'
import { 話者の選択欄のクラス } from './style.css.ts'

// 話者を決めていないことは、選択欄の値の都合で空文字として持ち、外へは null で返す。
const 話者未定の値 = ''

// 名前が空の登場人物は、登場人物の区画で足した直後であり、選択肢に何も出ないと選べないため、見出しを出す。
const 名前の無い登場人物の見出し = '(名前なし)'

// 話者の選択欄とは、台詞のブロックの話者を、登録済みの登場人物から選ぶ選択欄のことである。自由入力はさせない。
// 選択肢は、登場人物の並びが変わったときだけ作り直す(開いている選択肢と選んでいる値を、映し直しで壊さないため)。
// 送信中は、選んだ値を最後に映した物語帳の値へ戻さない(送った結果が映る前に、選んだ値が元へ戻って見えるため)。
export class 話者の選択欄 extends SelectC {
    private 選択肢の指紋 = ''
    private 映したことがあるか = false

    constructor(
        ブロック: string,
        private readonly 状態: 物語編集のページの状態,
        操作: 本文の操作係,
    ) {
        super({ class: 話者の選択欄のクラス })
        this.onFocus(() => 操作.触れた(ブロック))
        this.onSelectChange(() => 操作.話者を変える(ブロック, this.選んでいる話者()))
    }

    映す(登場人物List: readonly 登場人物の表示用の素データ[], 話者識別子: string | null): void {
        this.選択肢を映す(登場人物List)
        if (this.映したことがあるか && this.状態.送信中か()) return
        this.映したことがあるか = true
        const 値 = 話者識別子 ?? 話者未定の値
        if (this.getValue() !== 値) this.setValue(値)
    }

    private 選択肢を映す(登場人物List: readonly 登場人物の表示用の素データ[]): void {
        const 指紋 = JSON.stringify(登場人物List.map((人物) => [人物.識別子, 人物.名前]))
        if (指紋 === this.選択肢の指紋) return
        this.選択肢の指紋 = 指紋
        const 映す前の値 = this.getValue()
        this.setOptions([
            { value: 話者未定の値, text: '(話者未定)' },
            ...登場人物List.map((人物) => ({ value: 人物.識別子, text: 人物.名前 === '' ? 名前の無い登場人物の見出し : 人物.名前 })),
        ])
        this.setValue(映す前の値)
    }

    private 選んでいる話者(): string | null {
        const 値 = this.getValue()
        return 値 === 話者未定の値 ? null : 値
    }
}
