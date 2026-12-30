# 輸出範例 · An example of the output

這裡的聊天是**虛構的**，人名、內容、網址都是編的。兩個檔案是同一次執行會寫出的那一對：

* [`example.txt`](example.txt)：實際檔名會是 `[LINE] 週末爬山小隊.txt`
* [`example.json`](example.json)：實際檔名會是 `[LINE] 週末爬山小隊.json`

The chat here is **made up**. The two files are the pair one run writes. An English reading of every field follows the Chinese one.

## TXT

LINE 自己「匯出聊天」的格式：第一行是標題，每一天前面有一行日期，每則訊息是「時間、Tab、傳送者、Tab、文字」。

* 自己的訊息寫在 `--me` 給的名字底下（預設「我」）。
* 沒有傳送者的那一行（`06:58	小安已收回訊息`）是通知（有人加入、離開、收回訊息），和 LINE 匯出的寫法一樣：時間、一個 Tab、文字。**時間不一樣**：LINE 匯出的是通知真正的時間，但畫面上沒有顯示，所以這裡寫的是同一天前一則訊息的時間；當天前面還沒有訊息時寫 `00:00`。要分辨請看 JSON，那裡的通知沒有 `time`。
* 你自己收回的訊息（「您已收回訊息」）不寫進 TXT，LINE 匯出的也沒有；JSON 裡有。
* 一則訊息有好幾行時，第二行起前面是兩個 Tab。
* `[貼圖]`、`[照片]` 是 LINE 在那個位置寫的字；圖片本身不會存。

紀錄不完整時，TXT 的標題下面會多一行 `不完整：…`（中英文各一句），寫明只往回讀到哪一天、為什麼停下、有幾處可能少了訊息。LINE 自己匯出的檔案在這個位置寫的是儲存日期。沒有這一行，就是讀到了開頭，而且沒有發現接不上的地方。

## JSON

| 欄位 | 意思 |
|---|---|
| `format` | 格式的名稱與版本，目前是 `aletsch-transcript/2` |
| `source` | 從哪一種 LINE 讀的：`line-windows`、`line-mac`、`line-android`、`line-android-app` |
| `title` | 聊天的名稱 |
| `reached_start` | 有沒有讀到聊天的開頭；從電腦版 LINE 讀的永遠是 `false`，因為電腦上可能只有一部分。範例裡是 `false`：這份只是聊天後面的一段 |
| `ended` | 為什麼停下：`beginning`（讀到開頭；只有從手機讀的才會這樣說）、`this_computer`（這台電腦的 LINE 沒有更早的了，手機上可能還有）、`since`（只要求讀到那一天）、`time`（時間到）、`stopped`（使用者停止）、`memory`（LINE 的記憶體快用完）、`lines`（手機 App 一次能讀的行數）、`left`（聊天室離開畫面或 LINE 關閉）、`stuck`（捲不上去）、`words`（日期或時間的寫法看不懂）、`failed`（中途出錯） |
| `read_back_to` | 沒有讀到開頭時，讀到的最早一天；讀到開頭就沒有這一欄 |
| `gaps` | 有幾處前後兩個畫面接不上，那裡可能少了訊息。範例裡是 `1` |
| `kind` | 聊天的種類（`friend`、`group`、`community`、`official`）。只有在 Windows 上加了 `--chat-kind` 才有，所以範例裡沒有 |
| `lines` | 訊息，由舊到新 |
| `lines[].date`、`time` | 日期與時間，照那台裝置上 LINE 顯示的。LINE 沒有顯示時間的那一行（通知，例如範例裡的「小安已收回訊息」）沒有 `time` |
| `lines[].sender` | 傳送者。空字串 `""` 是你自己；通知沒有這個欄位；`null` 是 LINE 沒有說這則訊息是誰的（例如 LINE for Mac 的通話紀錄），這種訊息有 `time` |
| `lines[].text` | 文字。寫的永遠是畫面樹的字（只看截圖的讀法則是辨識出來的字） |
| `lines[].seen` | 0 到 100：畫面樹說的這則訊息的字，有百分之幾在截圖裡也照順序看到了 |
| `screens`、`lines[].screens` | 加了 `--keep-screens` 才有（範例裡沒有）：存畫面的資料夾名稱，以及看得到這則訊息的圖片檔名 |
| `lines[].cut` | 只有 `true` 或沒有這一欄。`true`：LINE 在畫面上只顯示了這則訊息的開頭，`text` 也只到那裡（只看截圖的讀法才會有；範例裡沒有） |

**和 `/1` 不同的地方**：`/1` 給沒有顯示時間的那一行寫前一則訊息的時間，`/2` 不寫 `time`。讀取的程式要能接受沒有這一欄。

### `seen` 怎麼看

* `100`：截圖裡每個字都看到了。範例裡大部分是這樣。
* `96`：差一兩個字，通常是標點或辨識的小差異。
* `70`（範例裡帶網址的那一則）：三成的字在截圖裡沒看到。網址、表情符號、很短的訊息最容易這樣，多半是辨識沒讀好。**檔案裡的字沒有少**，寫的還是畫面樹的全文；這個數字只是告訴你這一則值得自己看一眼。
* 沒有 `seen`（範例裡的貼圖、照片、通知）：這一則沒有核對。原因可能是它不是文字、沒有完整出現在拍到的畫面上、用了 `--ocr off`，或用的是只看截圖的讀法。

### 什麼時候不能當成完整的紀錄

範例故意做成不完整的樣子：`reached_start` 是 `false`、`gaps` 是 `1`。實際遇到這兩種情況之一，就表示可能少了訊息：前者是沒讀到開頭，後者是中間有地方接不上。執行結束時終端機（或視窗）的報告也會寫出這兩件事。

只看截圖的讀法（`--source picture`）另外會在讀不出內容的訊息位置寫一行 `[未能讀出的內容]`，傳送者與時間照寫。

## In English

**TXT** is the format LINE's own "export chat" writes: a title line, a line with the date before each day, and each message as time, tab, sender, tab, text. Your own messages stand under the name given with `--me` (default `我`). A message LINE does not tell the sender of stands under `[LINE 沒有說是誰]` ("LINE does not say who"). A line with no sender is a notice (somebody joined, left, unsent a message), written as LINE's export writes it: time, tab, text. **Its time is not LINE's:** LINE exports the notice's real time but does not show it on the screen, so here it stands at the time of the message before it on that day, or at `00:00` if there is none; the JSON tells the two apart, since a notice has no `time` there. A message you unsent yourself is left out, as in LINE's export; the JSON has it. Further lines of one message begin with two tabs. `[貼圖]` (sticker) and `[照片]` (photo) are the words LINE writes in that place; the pictures themselves are not saved. Where the transcript is not whole, a line under the title says so (`不完整：… Incomplete: …`): back to which day it was read, why it stopped, and in how many places messages may be missing. LINE's own export has the day it was saved there. Without that line the beginning was reached and no gap was found.

**JSON**

| Field | Meaning |
|---|---|
| `format` | name and version of the format, `aletsch-transcript/2` |
| `source` | which LINE it was read from: `line-windows`, `line-mac`, `line-android`, `line-android-app` |
| `title` | the chat's title |
| `reached_start` | whether the beginning of the chat was reached; always `false` from LINE on a computer, which may hold only a part. `false` in the example: it is only the later part of the chat |
| `ended` | why reading ended: `beginning` (said only of a phone), `this_computer` (LINE on this computer has nothing older; the phone may), `since` (the day asked for), `time`, `stopped` (by the user), `memory` (LINE's was nearly used up), `lines` (the Android app's limit), `left` (the chat left the screen, or LINE ended), `stuck` (the list went no further), `words` (a day or a time written in a way that is not understood), `failed` (something broke) |
| `read_back_to` | the oldest day read, where the beginning was not reached; absent otherwise |
| `gaps` | how often two screens could not be joined; messages may be missing there. `1` in the example |
| `kind` | `friend`, `group`, `community` or `official`; only with `--chat-kind` on Windows, so absent here |
| `lines` | the messages, oldest first |
| `lines[].date`, `time` | as LINE shows them on that device. A line LINE shows no time with (a notice, such as the unsent message in the example) has no `time` |
| `lines[].sender` | the sender; `""` is you; a notice has no such field; `null` where LINE does not tell who a message is from (the record of a call in LINE for Mac, say): such a message has a `time` |
| `lines[].text` | the text: always what the app told of its screen (with `--source picture`, what was recognised) |
| `lines[].seen` | 0 to 100: of the characters the app told for this message, how many the picture showed too, in the same order |
| `screens`, `lines[].screens` | only with `--keep-screens` (absent here): the folder of the kept screens, and the pictures this message is seen in |
| `lines[].cut` | `true` or absent. `true`: LINE showed only the beginning of this message on the screen, and `text` ends there too (only with `--source picture`; none in the example) |

**What changed from `/1`.** `/1` gave a line without a time the time of the message before it; `/2` leaves `time` out. A program that reads the file has to bear that.

**Reading `seen`.** `100`: every character was also seen in the picture. `70` (the message with the address): three in ten were not seen in the picture, which mostly means the recognition read it badly (addresses, emoji, very short messages). Nothing is missing from the file: the text written is still all of what the app told. The number says where to look. No `seen` (the sticker, the photo, the notice): that message was not checked, because it is not text, never stood whole in a picture, `--ocr off` was given, or the run read pictures alone.

**When not to take it as complete.** If `reached_start` is `false` or `gaps` is not `0`, messages may be missing. The report at the end of a run says both. With `--source picture`, a message that was seen but could not be read is written as `[未能讀出的內容]` ("content that could not be read") with its sender and time.
