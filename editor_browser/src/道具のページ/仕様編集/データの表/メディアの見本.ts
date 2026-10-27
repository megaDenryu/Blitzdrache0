import { DivC, img, span } from 'sengen-ui'
import { メディア種別の表示名, type メディア種別 } from '../編集モデル/メディア種別.ts'
import { ドロップの印, メディアの見本のクラス, 画像の見本のクラス } from './style.css.ts'

// メディアの見本の受け手とは、見本へ文字やファイルが落とされたとき、見本を押されたときの行き先のことである。
export interface Iメディアの見本の受け手 {
    落とされた(値: string): void
    拡大を求められた(): void
}

// メディアの見本とは、メディアのセルの値を小さく見せ、押すと拡大を求め、文字かファイルを落とすと値として渡す四角のことである。
// 画像のときは縮小した画像を、それ以外のときは種別の名前を見せる。
export class メディアの見本 extends DivC {
    private 種別の今: メディア種別 | undefined
    private 値の今 = ''

    constructor(private readonly 受け手: Iメディアの見本の受け手) {
        super({ class: メディアの見本のクラス })
        this.setAttribute(ドロップの印.attribute, ドロップの印.value.外)
        this.onClick(() => 受け手.拡大を求められた())
        this.addTypedEventListener('dragover', (イベント) => {
            イベント.preventDefault()
            this.setAttribute(ドロップの印.attribute, ドロップの印.value.上)
        })
        this.addTypedEventListener('dragleave', () => this.setAttribute(ドロップの印.attribute, ドロップの印.value.外))
        this.addTypedEventListener('drop', (イベント) => {
            イベント.preventDefault()
            this.setAttribute(ドロップの印.attribute, ドロップの印.value.外)
            this.落とされた中身を読む(イベント.dataTransfer)
        })
    }

    映す(種別: メディア種別, 値: string): void {
        if (種別 === this.種別の今 && 値 === this.値の今) return
        this.種別の今 = 種別
        this.値の今 = 値
        this.clearChildren()
        this.child(種別 === 'image' && 値 !== '' ? img({ src: 値, class: 画像の見本のクラス }) : span({ text: メディア種別の表示名(種別) }))
    }

    private 落とされた中身を読む(移送物: DataTransfer | null): void {
        const 文 = 移送物?.getData('text/plain')
        if (文 !== undefined && 文 !== '') {
            this.受け手.落とされた(文)
            return
        }
        const ファイル = 移送物?.files[0]
        if (ファイル === undefined) return
        const 読み込み器 = new FileReader()
        読み込み器.onload = () => {
            if (typeof 読み込み器.result === 'string') this.受け手.落とされた(読み込み器.result)
        }
        読み込み器.readAsDataURL(ファイル)
    }
}
