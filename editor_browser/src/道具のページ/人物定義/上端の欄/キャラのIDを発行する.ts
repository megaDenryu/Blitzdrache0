// 新しい キャラのID を、ブラウザで UUID のバージョン4として発行する。小文字の16進で 8-4-4-4-12 に書く。
// crypto.randomUUID を使わないのは、HTTPS か localhost でしか定義されず、スマホが IP アドレスへ http でつなぐ形で落ちるためである(物語編集の識別子の発行と同じ理由)。
export function キャラのIDを発行する(): string {
    const バイトList = crypto.getRandomValues(new Uint8Array(16))
    バイトList[6] = (バイトList[6] & 0x0f) | 0x40
    バイトList[8] = (バイトList[8] & 0x3f) | 0x80
    const 十六進 = Array.from(バイトList, (バイト) => バイト.toString(16).padStart(2, '0')).join('')
    return [十六進.slice(0, 8), 十六進.slice(8, 12), 十六進.slice(12, 16), 十六進.slice(16, 20), 十六進.slice(20, 32)].join('-')
}
