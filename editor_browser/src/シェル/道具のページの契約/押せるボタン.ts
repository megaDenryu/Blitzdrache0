import { ButtonC } from 'sengen-ui'
import { ボタンのクラス } from './共通の見た目.css.ts'

// 押せるボタンとは、指で押せる高さを持つ、シェルと道具のページが共有するボタンのことである。
export class 押せるボタン extends ButtonC {
    constructor(文: string) {
        super({ text: 文, class: ボタンのクラス })
    }

    使えるかを設定する(使える: boolean): this {
        return this.setDisabled(!使える)
    }
}
