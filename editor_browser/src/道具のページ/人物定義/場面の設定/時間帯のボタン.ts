import { ButtonC } from 'sengen-ui'
import { ボタンのクラス } from '../../../シェル/道具のページの契約/index.ts'
import { 時間帯のボタンのクラス, 時間帯の押下の属性, 時間帯の知らない名前の属性 } from './style.css.ts'

// 時間帯のボタンとは、場面の条件の時間帯の名前1つを、入れる・外す切り替えのボタンのことである。押している間は、その時間帯が条件に入っている。
// 進行の定義に無い名前は、定義に無いと分かる文を出し、押して外せる。
export class 時間帯のボタン extends ButtonC {
    private 名前の今: string | undefined
    private 表示の鍵 = ''

    constructor(押した: (名前: string) => void) {
        super({ class: [ボタンのクラス, 時間帯のボタンのクラス] })
        this.onClick(() => {
            if (this.名前の今 !== undefined) 押した(this.名前の今)
        })
    }

    // 使えるかが偽のとき(送信中)は押せない。前の条件の変更の結果が映る前に押すと、古い条件から新しい条件を作って上書きするためである。
    映す(名前: string, 押しているか: boolean, 進行の定義にあるか: boolean, 使えるか: boolean): void {
        this.名前の今 = 名前
        const 鍵 = JSON.stringify([名前, 押しているか, 進行の定義にあるか, 使えるか])
        if (鍵 === this.表示の鍵) return
        this.表示の鍵 = 鍵
        this.setDisabled(!使えるか)
        this.setTextContent(進行の定義にあるか ? 名前 : `「${名前}」(進行の定義に無い)`)
        this.setAttribute('aria-pressed', String(押しているか))
        this.toggleAttribute(時間帯の押下の属性.attribute, 押しているか, 時間帯の押下の属性.value.押している)
        this.toggleAttribute(時間帯の知らない名前の属性.attribute, !進行の定義にあるか, 時間帯の知らない名前の属性.value.知らない名前)
    }
}
