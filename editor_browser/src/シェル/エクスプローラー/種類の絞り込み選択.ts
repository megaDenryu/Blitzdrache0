import { SelectC } from 'sengen-ui'
import type { 種類の絞り込みの候補 } from '../モデル/プロジェクトの木/種類の絞り込みの候補.ts'
import { 入力欄のクラス } from '../道具のページの契約/index.ts'

// 絞り込まない選択肢の値である。選択欄の値は文字列だけなので、種類の見出しと重ならない空の文字列を使う(見出しは空にならない)。
const すべての種類の値 = ''

// 種類の絞り込み選択とは、木に出す行を、種類の見出しで絞る選択欄のことである。候補を入れ替えても、選んでいた見出しは、状態が持つ選択に合わせて選んだままにする。
export class 種類の絞り込み選択 extends SelectC {
    constructor() {
        super({ class: 入力欄のクラス })
        this.候補を映す({ 見出しList: [], 選んでいる見出し: null })
    }

    候補を映す(候補: 種類の絞り込みの候補): void {
        this.setOptions([
            { value: すべての種類の値, text: 'すべての種類', selected: 候補.選んでいる見出し === null },
            ...候補.見出しList.map((見出し) => ({ value: 見出し, text: 見出し, selected: 見出し === 候補.選んでいる見出し })),
        ])
    }

    選んでいる見出し(): string | null {
        const 値 = this.getValue()
        return 値 === すべての種類の値 ? null : 値
    }
}
