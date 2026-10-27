import { audio, div, DivC, img, video, type AudioC, type ImgC, type VideoC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import type { メディア種別 } from '../編集モデル/メディア種別.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import {
    モーダルの印,
    モーダルの音声のクラス,
    モーダルの画像のクラス,
    モーダルの動画のクラス,
    モーダルのメディアのクラス,
    モーダルの中身のクラス,
    モーダルの枠のクラス,
} from './style.css.ts'

// メディアのモーダルとは、データの表のメディアのセルを拡大して見せる、画面全体を覆う表示のことである。開いているかと内容は、見せ方のモーダルが持つ。
// 枠か×を押すと閉じる(中身を押しても閉じない)。閉じたときは中身を捨てる(動画と音声の再生を止めるため)。
// 内容が変わったときだけメディアを作り直す(映し直しのたびに動画を最初から再生しないため)。
export class メディアのモーダル extends DivC {
    private readonly メディアの置き場 = div({ class: モーダルのメディアのクラス })
    private 内容の鍵 = ''

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        操作: 仕様編集の操作係,
    ) {
        super({ class: モーダルの枠のクラス })
        this.onClick(() => 操作.モーダルを閉じる())
        const 閉じるボタン = new 押せるボタン('×').setAttribute('aria-label', '閉じる')
        閉じるボタン.onClick(() => 操作.モーダルを閉じる())
        const 中身 = div({ class: モーダルの中身のクラス }).childs([閉じるボタン, this.メディアの置き場])
        中身.onClick((イベント) => イベント.stopPropagation())
        this.child(中身)
    }

    映す(): void {
        const 内容 = this.状態.見せ方.モーダル()
        this.toggleAttribute(モーダルの印.attribute, 内容.表示中, モーダルの印.value.開いている)
        const 鍵 = 内容.表示中 ? `${内容.種別}\n${内容.url}` : ''
        if (鍵 === this.内容の鍵) return
        this.内容の鍵 = 鍵
        this.メディアの置き場.clearChildren()
        if (内容.表示中) this.メディアの置き場.child(メディアを作る(内容.種別, 内容.url))
    }
}

function メディアを作る(種別: メディア種別, url: string): ImgC | VideoC | AudioC {
    switch (種別) {
        case 'image':
            return img({ src: url, class: モーダルの画像のクラス })
        case 'video':
            return video({ src: url, controls: true, autoplay: true, class: モーダルの動画のクラス })
        case 'audio':
            return audio({ src: url, controls: true, autoplay: true, class: モーダルの音声のクラス })
    }
}
