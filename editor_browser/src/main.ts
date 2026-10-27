import { div, DocumentBodyC } from 'sengen-ui'
import { 幅の区分の見張り } from './シェル/幅の区分/index.ts'
import { Web通信, 変更の通知の接続, 経路 } from './通信/index.ts'

// コンポジションルート。通信の層と幅の区分の見張りを作ってつなぐ。
// シェルの画面と道具のページの登録は、このあと足す。ここでは、つながったことが画面の文で分かる程度に留める。
function 起動する(): void {
    const 通信 = new Web通信((入力, 設定) => window.fetch(入力, 設定))
    const 通知の接続先 = `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}${経路.変更の通知}`
    const 接続 = new 変更の通知の接続(通知の接続先, (url) => new WebSocket(url))
    const 見張り = new 幅の区分の見張り((条件) => window.matchMedia(条件))

    const 接続の表示 = div({ text: `通知の接続: ${接続.状態()}` })
    const 幅の表示 = div({ text: `幅の区分: ${見張り.今の区分()}` })
    const 保存先の表示 = div({ text: '保存先の一覧: 取得中' })
    new DocumentBodyC().childs([div().childs([接続の表示, 幅の表示, 保存先の表示])])

    接続.状態を購読する((状態) => 接続の表示.setTextContent(`通知の接続: ${状態}`))
    接続.通知を購読する((通知) => 接続の表示.setTextContent(`通知の接続: ${接続.状態()}(最後の通知: ${通知.種類})`))
    見張り.購読する((区分) => 幅の表示.setTextContent(`幅の区分: ${区分}`))
    接続.開始する()

    void 通信.保存先を一覧する().then((結果) => {
        保存先の表示.setTextContent(`保存先の一覧: ${結果.種類}`)
    })
}

起動する()
