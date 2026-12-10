import { SelectC } from 'sengen-ui'
import { 話者の候補欄のクラス } from './style.css.ts'

const 見出しの値 = ''

// 話者の候補欄とは、話者の欄へ入れる名前を候補から選ぶ選択欄のことである。話者は自由にも書けるので、候補は補助であり、選ぶと選んだ名前を渡して、見出しへ戻る。
// 候補が変わったときだけ選択肢を作り直す(開いている選択肢を映し直しで壊さないため)。
export class 話者の候補欄 extends SelectC {
    private 候補の指紋 = ''

    constructor(private readonly 選んだとき: (話者: string) => void) {
        super({ class: 話者の候補欄のクラス })
        this.setAttribute('aria-label', '話者を候補から選ぶ')
        this.onSelectChange(() => this.選んだ())
    }

    映す(候補List: readonly string[]): void {
        const 指紋 = JSON.stringify(候補List)
        if (指紋 === this.候補の指紋) return
        this.候補の指紋 = 指紋
        this.setOptions([{ value: 見出しの値, text: '候補から選ぶ' }, ...候補List.map((候補) => ({ value: 候補, text: 候補 }))])
        this.setValue(見出しの値)
    }

    private 選んだ(): void {
        const 値 = this.getValue()
        if (値 === 見出しの値) return
        this.setValue(見出しの値)
        this.選んだとき(値)
    }
}
