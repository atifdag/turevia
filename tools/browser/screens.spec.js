// İş panosu, takvim, akış, sohbet, e-posta, notlar ve kayan kartları gerçek tarayıcılarda sınar.
// Tests the task board, calendar, timeline, chat, email, notes and sliding cards in real browsers.

import { expect, focused, open, test } from "./page.js";

const at = (page, name, rest = "lang=tr") => open(page, `/hydrate/?page=${name}&${rest}`);
const tab = (page, name) => page.getByRole("tab", { name }).click();

test.describe("işler", () => {
  const column = (page, name) => page.getByRole("region", { name }).locator(".tv-task-title");

  // Neyi: iş kartının klavyeyle taşınması. Niçin: kart başka sütunda yeniden çizilir; odak onunla
  // gitmezse ikinci adım atılamaz. Nasıl: kart iki kez taşınır, her seferinde odağına ve sırasına
  // bakılır.
  // What: a card is moved by keyboard. Why: the card is drawn again in another column, and if the
  // focus did not follow, a second step could not be made. How: the card is moved twice and its
  // focus and order are looked at each time.
  test("kart klavyeyle gezilir ve taşınır, odak kartta kalır", async ({ page }) => {
    await at(page, "work");
    const offer = page.getByRole("button", { name: "Teklifi gönder", exact: true });
    await offer.focus();
    await page.keyboard.press("ArrowRight");
    await expect(focused(page)).toHaveText("Sunucuyu taşı");
    await page.keyboard.press("ArrowLeft");
    await expect(offer).toBeFocused();
    await page.keyboard.press("ControlOrMeta+ArrowRight");
    await expect(column(page, "Sürüyor")).toHaveText(["Teklifi gönder", "Sunucuyu taşı", "Aylık raporu yaz"]);
    await expect(offer).toBeFocused();
    await page.keyboard.press("ControlOrMeta+ArrowDown");
    await expect(column(page, "Sürüyor")).toHaveText(["Sunucuyu taşı", "Teklifi gönder", "Aylık raporu yaz"]);
    await expect(offer).toBeFocused();
    await page.keyboard.press("Enter");
    const edit = page.getByRole("dialog", { name: "İşi düzenle" });
    await expect(edit.getByRole("textbox", { name: "İş", exact: true })).toHaveValue("Teklifi gönder");
  });

  // Neyi: kartın sürüklenerek ve menüsünden taşınması. Niçin: ikisi ayrı yoldan aynı kurala varır;
  // kart bırakılan yerin bir yanına düşmemelidir. Nasıl: bir kart öteki kartın üst kenarına
  // bırakılır, biri menüden taşınır.
  // What: a card is moved by dragging and from its menu. Why: the two reach the same rule in
  // separate ways, and a card must not land one place off. How: a card is dropped on the upper edge
  // of another one, and one is moved from its menu.
  test("kart fareyle ve menüsüyle taşınır", async ({ page }) => {
    await at(page, "work");
    const card = (id) => page.locator(`[data-card=${id}]`);
    await card("offer").dragTo(card("training"), { targetPosition: { x: 40, y: 5 } });
    await expect(column(page, "Bitti")).toHaveText(["Teklifi gönder", "Eğitimi hazırla", "Yedekleri sına"]);
    await page.getByRole("button", { name: "Eğitimi hazırla seçenekleri" }).press("Enter");
    await page.getByRole("menuitem", { name: "Taşı: Yapılacak" }).press("Enter");
    await expect(column(page, "Yapılacak")).toHaveText(["Eğitimi hazırla", "Sözleşmeyi gözden geçir", "Fiyat listesini yenile"]);
  });

  // Neyi: Arapçada sağ okun önceki sütuna gitmesi. Niçin: sütunlar sağdan başlar; ok ekrandaki yönü
  // izlemelidir. Nasıl: ikinci sütundaki karttan sağ okla gidilir.
  // What: in Arabic the right arrow goes to the previous column. Why: the columns start from the
  // right and the arrow must follow the direction on the screen. How: the right arrow is pressed on
  // a card of the second column.
  test("sağdan sola dilde sağ ok önceki sütuna gider", async ({ page }) => {
    await at(page, "work", "lang=ar");
    await page.locator("[data-card=server] .tv-task-title").focus();
    await page.keyboard.press("ArrowRight");
    await expect(focused(page)).toHaveText("إرسال العرض");
  });

  // Neyi: olay takviminin klavyeyle gezilmesi. Niçin: güne sığmayan olaylar yalnız sayıyla yazılır;
  // hepsine açılan listeden ulaşılır. Nasıl: ay sınırı oklarla geçilir, bugüne dönülür ve günün
  // listesi açılır.
  // What: the event calendar is walked by keyboard. Why: events that do not fit in a day are
  // written only as a number, and the list that opens is the way to all of them. How: the end of
  // the month is crossed with the arrows, today is found again and the list of the day is opened.
  test("takvim klavyeyle gezilir, gün bütün olaylarını açar", async ({ page }) => {
    await at(page, "work");
    await tab(page, "Takvim");
    const today = page.getByRole("button", { name: "25 Aralık 2026, Etkinlik sayısı: 5" });
    await expect(today).toHaveAttribute("aria-current", "date");
    await expect(today).toContainText("+2 daha");
    await today.focus();
    await page.keyboard.press("ArrowDown");
    await expect(focused(page)).toHaveAccessibleName("1 Ocak 2027, Etkinlik sayısı: 0");
    await expect(page.locator(".tv-agenda h2")).toHaveText("Ocak 2027");
    await page.keyboard.press("Home");
    await expect(today).toBeFocused();
    await page.keyboard.press("PageDown");
    await expect(page.locator(".tv-agenda h2")).toHaveText("Ocak 2027");
    await page.getByRole("button", { name: "Bugün", exact: true }).click();
    await today.press("Enter");
    const list = page.getByRole("dialog", { name: "25 Aralık 2026" });
    await expect(list.locator(".tv-event strong")).toHaveText([
      "İzin", "Haftalık toplantı", "Müşteri ziyareti", "Telefon görüşmesi", "Teklifi gönder",
    ]);
    await page.keyboard.press("Escape");
    await expect(today).toBeFocused();
  });

  // Neyi: günler süren olayın tek çizgi olması. Niçin: her güne ayrı yazılırsa ayrı olaylar
  // sanılır; hafta sonunda ise çizgi bölünmelidir. Nasıl: çizginin iki ucu günlerin yeriyle
  // karşılaştırılır, haftayı aşan olayın parçaları sayılır.
  // What: an event of several days is one line. Why: written on every day it would look like
  // separate events, but at the end of a week the line must be split. How: both ends of the line
  // are compared with the places of the days, and the parts of an event longer than a week are
  // counted.
  test("birkaç gün süren olay günlerinin üstünde tek çizgidir", async ({ page }) => {
    await at(page, "work");
    await tab(page, "Takvim");
    const day = async (number) => (await page.getByRole("button", { name: `${number} Aralık 2026,` }).boundingBox());
    const [first, last] = [await day(24), await day(25)];
    const strip = await page.locator(".tv-strip", { hasText: "İzin" }).boundingBox();
    expect(strip.x).toBeGreaterThanOrEqual(first.x);
    expect(strip.x + strip.width).toBeGreaterThan(last.x + last.width / 2);
    expect(strip.x + strip.width).toBeLessThanOrEqual(last.x + last.width);
    await expect(page.locator(".tv-strip", { hasText: "Fuar" })).toHaveCount(2);
  });

  // Neyi: panonun kişiye ve yazıya göre süzülmesi. Niçin: süzülmüş panoda taşınan kart, görünmeyen
  // kartların sırasını bozmamalıdır. Nasıl: bir kişi seçilir, kart taşınır, süzme kaldırılıp sıra
  // okunur; sonra aranır ve listeye geçilir.
  // What: the board is filtered by person and by text. Why: a card moved on a filtered board must
  // not break the order of the cards that are not seen. How: a person is chosen and a card is
  // moved, the filter is taken away and the order is read; then a search is made and the list is
  // opened.
  test("pano kişi resmiyle ve aramayla süzülür, taşınan kart gizlilerin sırasını bozmaz", async ({ page }) => {
    await at(page, "work");
    const omar = page.getByRole("group", { name: "Sorumluya göre süz" }).getByRole("button", { name: "Omar Salim" });
    await omar.click();
    await expect(omar).toHaveAttribute("aria-pressed", "true");
    await expect(page.locator(".tv-task-title")).toHaveText([
      "Sözleşmeyi gözden geçir", "Sunucuyu taşı", "Faturaları karşılaştır",
    ]);
    await page.getByRole("button", { name: "Faturaları karşılaştır", exact: true }).focus();
    await page.keyboard.press("ControlOrMeta+ArrowLeft");
    await expect(column(page, "Sürüyor")).toHaveText(["Faturaları karşılaştır", "Sunucuyu taşı"]);
    await omar.click();
    await expect(column(page, "Sürüyor")).toHaveText([
      "Faturaları karşılaştır", "Sunucuyu taşı", "Aylık raporu yaz",
    ]);
    await page.getByRole("main").getByRole("searchbox").fill("trv-88");
    await expect(page.locator(".tv-task-title")).toHaveText(["Eğitimi hazırla"]);
    await page.getByRole("radio", { name: "Liste" }).check();
    await expect(page.locator("tbody tr")).toHaveCount(1);
  });

  // Neyi: işin eklenmesi, yorum yazılması ve silinmesi. Niçin: üçü aynı kaydı ayrı pencerelerden
  // değiştirir. Nasıl: yeni iş eklenir, açılıp yorum yazılır ve onaylanarak silinir.
  // What: a job is added, commented on and deleted. Why: the three change the same record from
  // separate windows. How: a new job is added, opened for a comment and deleted after the question.
  test("iş eklenir, düzenlenir ve silinir", async ({ page }) => {
    await at(page, "work");
    await page.getByRole("button", { name: "İş ekle" }).last().click();
    const add = page.getByRole("dialog", { name: "İş ekle" });
    await add.getByRole("textbox", { name: "İş", exact: true }).fill("Toplantı odasını ayırt");
    await add.getByRole("button", { name: "Kaydet" }).click();
    const own = page.locator(".tv-task", { hasText: "Toplantı odasını ayırt" });
    await own.locator(".tv-task-title").click();
    const edit = page.getByRole("dialog", { name: "İşi düzenle" });
    await edit.getByRole("textbox", { name: "Yorum yazın" }).fill("Saat on uygun.");
    await edit.getByRole("button", { name: "Gönder" }).click();
    await expect(edit.locator("blockquote")).toHaveText(["Saat on uygun."]);
    await edit.getByRole("button", { name: "Sil", exact: true }).click();
    await page.getByRole("dialog", { name: "Toplantı odasını ayırt silinsin mi?" }).getByRole("button", { name: "Sil", exact: true }).click();
    await expect(own).toHaveCount(0);
  });

  // Neyi: eski kayıtların düğmeyle gelmesi ve akışın süzülmesi. Niçin: gelecek kayıt kalmayınca
  // duran düğme kullanıcıyı boşuna bastırır. Nasıl: düğmeye basılır, sayı arttıktan sonra düğmenin
  // kalktığına bakılır ve yorumlar seçilir.
  // What: older records come with a button and the stream is filtered. Why: a button that stays
  // when nothing is left makes the user press for nothing. How: the button is pressed, it must go
  // once the count grows, and the comments are chosen.
  test("akış türe göre süzülür, eski kayıtlar düğmeyle gelir", async ({ page }) => {
    await at(page, "work");
    await tab(page, "Akış");
    const records = page.locator(".tv-timeline li");
    const before = await records.count();
    const more = page.getByRole("button", { name: "Daha fazla göster" });
    await more.click();
    await expect.poll(() => records.count()).toBeGreaterThan(before);
    await expect(more).toHaveCount(0);
    await page.getByRole("radio", { name: "Yorumlar" }).check();
    await expect(records.locator("blockquote")).toHaveCount(await records.count());
  });

  // Neyi: akışın günlere bölünmesi. Niçin: yakın günler sözle, eskiler tarihle yazılmazsa kullanıcı
  // neyin ne zaman olduğunu hesaplamak zorunda kalır. Nasıl: başlıklar eski kayıtlar gelmeden önce
  // ve sonra, saatler de sırayla okunur.
  // What: the stream is split into days. Why: without words for near days and dates for old ones
  // the user would have to work out when things happened. How: the headings are read before and
  // after the older records come, and the times are read in order.
  test("akış günlere bölünür, yeni üsttedir", async ({ page }) => {
    await at(page, "work");
    await tab(page, "Akış");
    await expect(page.locator(".tv-timeline h3")).toHaveText(["Bugün", "Dün"]);
    await page.getByRole("button", { name: "Daha fazla göster" }).click();
    await expect(page.locator(".tv-timeline h3")).toHaveText(["Bugün", "Dün", "21 Aralık 2026", "18 Aralık 2026"]);
    await expect(page.locator(".tv-timeline section").first().locator("li")).toContainText(["14:20", "11:45", "09:05", "03:00"]);
  });
});

test.describe("onay akışı", () => {
  const step = (page, id) => page.locator(`[data-step="${id}"]`);
  const panel = (page) => page.getByRole("complementary").filter({ has: page.getByRole("heading", { name: /Noktayı düzenle|Ayrıntılar/ }) });

  // Belge eklenip akış başlatılabilmeli; kişisi olmayan noktayla başlarsa belge orada takılır. Dosya
  // seçilir, eklenen boş nokta yüzünden başlatma reddedilir, kişi seçilince akış başlar ve açılır.
  // A document can be added and its flow started; if it started with a step without people it would be
  // stuck there. A file is chosen, starting is refused because of an added empty step, and once a
  // person is chosen the flow starts and opens.
  test("belge eklenir, akış düzenlenir ve başlatılır", async ({ page }) => {
    await at(page, "new-flow");
    await page.locator("input[type=file]").setInputFiles({ name: "Kira sözleşmesi.pdf", mimeType: "application/pdf", buffer: Buffer.from("x") });
    await expect(page.getByRole("textbox", { name: "Belgenin adı" })).toHaveValue("Kira sözleşmesi");
    await page.getByRole("button", { name: "İleri", exact: true }).press("Enter");
    await page.getByRole("button", { name: "Buraya nokta ekle" }).last().press("Enter");
    await expect(step(page, "step-1")).toBeFocused();
    await expect(step(page, "step-1")).toContainText("Kişi seçilmedi");
    await page.getByRole("button", { name: "Akışı başlat" }).press("Enter");
    await expect(page.getByRole("alert").filter({ hasText: "Kişi seçilmemiş nokta var" })).toBeVisible();
    await panel(page).getByRole("button", { name: "Lina Noor" }).press("Enter");
    await panel(page).getByRole("textbox", { name: "Noktanın adı" }).fill("Arşiv");
    await expect(step(page, "step-1")).toContainText("Arşiv");
    await page.getByRole("button", { name: "Akışı başlat" }).press("Enter");
    await expect(page.getByRole("heading", { name: "Kira sözleşmesi" })).toBeVisible();
    await expect(step(page, "sales")).toContainText("Şu an burada");
    await expect(step(page, "step-1")).toContainText("Lina Noor");
  });

  // Nokta klavyeyle, düğmeyle ve fareyle taşınmalı; odak kaybolursa klavye kullanan yerini yitirir.
  // Aynı nokta üç yolla taşınır, silinir ve odağın kaldığı yere bakılır.
  // A step must move with the keyboard, the buttons and the mouse; if the focus is lost, a keyboard
  // user loses their place. The same step is moved in the three ways and removed, and the place of the
  // focus is checked.
  test("nokta taşınır ve silinir, odak akışta kalır", async ({ page }) => {
    await at(page, "new-flow");
    await page.locator("input[type=file]").setInputFiles({ name: "Teklif.pdf", mimeType: "application/pdf", buffer: Buffer.from("x") });
    await page.getByRole("button", { name: "İleri", exact: true }).press("Enter");
    const order = () => page.locator("[data-step]").evaluateAll((all) => all.map((one) => one.dataset.step).join(" "));
    await step(page, "head").focus();
    await page.keyboard.press("ArrowUp");
    await expect(step(page, "finance")).toBeFocused();
    await page.keyboard.press("ControlOrMeta+ArrowUp");
    await expect.poll(order).toBe("finance sales head");
    await expect(step(page, "finance")).toBeFocused();
    await page.keyboard.press("Enter");
    await panel(page).getByRole("button", { name: "Aşağı taşı" }).press("Enter");
    await expect.poll(order).toBe("sales finance head");
    await expect(step(page, "finance")).toBeFocused();
    await step(page, "head").dragTo(step(page, "sales"), { targetPosition: { x: 40, y: 4 } });
    await expect.poll(order).toBe("head sales finance");
    await expect(step(page, "head")).toBeFocused();
    await step(page, "sales").press("Enter");
    await panel(page).getByRole("button", { name: "Sil", exact: true }).press("Enter");
    await expect.poll(order).toBe("head finance");
    await expect(step(page, "finance")).toBeFocused();
  });

  // Süren akışta geçilen nokta değişmemeli; yoksa verilmiş onayın neye verildiği belirsizleşir. Reddin
  // nedeni de belgeyle gitmelidir. Geçilen nokta açılır, belge reddedilir ve seçilen yere dönüşü ile
  // geçmişteki neden okunur.
  // In a running flow a passed step must not change; otherwise it is unclear what was approved. The
  // reason for a rejection must go with the document too. The passed step is opened, the document is
  // rejected, and its return to the chosen place and the reason in the history are read.
  test("geçilen nokta kilitlidir, reddedilen belge nedeniyle geri döner", async ({ page }) => {
    await at(page, "flows");
    await page.getByText("Yıllık bakım sözleşmesi").first().click();
    await step(page, "legal").click();
    await expect(panel(page)).toContainText("Geçilen nokta değiştirilemez.");
    await expect(panel(page).getByRole("textbox")).toHaveCount(0);
    await page.getByRole("button", { name: "Reddet", exact: true }).press("Enter");
    const ask = page.getByRole("dialog", { name: "Belge reddedilsin mi?" });
    await ask.getByRole("button", { name: "Reddet", exact: true }).press("Enter");
    await expect(ask).toBeVisible();
    await ask.getByRole("textbox", { name: /Nedeni/ }).fill("Ek listesi eksik");
    await ask.getByRole("button", { name: "Reddet", exact: true }).press("Enter");
    await expect(ask).toBeHidden();
    await expect(step(page, "legal")).toContainText("Şu an burada");
    await expect(page.locator(".tv-timeline, main")).toContainText(["Ek listesi eksik"]);
  });
});

// Neyi: profildeki takip, beğeni, yorum ve gönderi. Niçin: düğmenin yazısı değişince odak ve sayı
// da doğru kalmalıdır. Nasıl: her biri klavyeyle yapılır; düğmenin yeni adı, sayısı ve odağı
// okunur.
// What: following, liking, commenting and posting on a profile. Why: when the text of a button
// changes, its focus and its number must stay right. How: each is done by keyboard and the new
// name, number and focus of the button are read.
test("profilde takip, beğeni, yorum ve gönderi çalışır", async ({ page }) => {
  await at(page, "profile");
  const main = page.getByRole("main");
  await main.getByRole("button", { name: "Takip et" }).press("Enter");
  await expect(main.getByRole("button", { name: "Takipten çık" })).toBeFocused();
  await expect(main.locator("dl", { hasText: "Takipçi" })).toContainText("1.241");
  const post = main.getByRole("article").first();
  await post.getByRole("button", { name: "Beğen (12)" }).press("Enter");
  await expect(post.getByRole("button", { name: "Beğendiniz (13)" })).toBeFocused();
  await post.getByRole("textbox", { name: "Yorum yazın" }).fill("Ben de varım.");
  await post.getByRole("button", { name: "Gönder" }).click();
  await expect(post.getByRole("listitem").last()).toContainText("Ben de varım.");
  await main.getByRole("textbox", { name: "Bir şey paylaşın" }).fill("Yeni yıl kutlu olsun.");
  await main.getByRole("button", { name: "Paylaş" }).first().click();
  await expect(main.getByRole("article")).toHaveCount(3);
  await expect(main.getByRole("article").first()).toContainText("Yeni yıl kutlu olsun.");
});

// Neyi: adayın durumunun değişmesi ve geri alınması. Niçin: satır listeden kalkınca yanlış basan
// kullanıcının tek yolu bildirimdir. Nasıl: aday müşteri yapılır, sayaca bakılır ve bildirimden
// geri alınır.
// What: the state of a lead changes and is undone. Why: once the row leaves the list, the notice is
// the only way back from a mistaken press. How: a lead is made a customer, the counter is read and
// the notice is used to undo.
test("adayın durumu değişir ve bildirimden geri alınır", async ({ page }) => {
  await at(page, "leads");
  const row = page.getByRole("row", { name: /Bora Tunç/ });
  await row.getByRole("button", { name: /Müşteri oldu/ }).click();
  await expect(row).toHaveCount(0);
  await expect(page.getByRole("radio", { name: "Müşteri olan (3)" })).toBeAttached();
  await page.locator(".tv-notice").getByRole("button", { name: "Geri al" }).click();
  await expect(row).toHaveCount(1);
});

// Neyi: panoda taşınan fırsatın öteki sekmelerde de değişmesi. Niçin: her sekme kendi verisini
// tutarsa toplamlar birbirini yalanlar. Nasıl: fırsat klavyeyle taşınır, listedeki durumu ve
// özetteki tutar okunur.
// What: a deal moved on the board changes on the other tabs too. Why: if every tab kept its own
// data, the totals would contradict each other. How: a deal is moved by keyboard, and its state in
// the list and the amount in the summary are read.
test("taşınan fırsat listede ve özette de değişir", async ({ page }) => {
  await at(page, "deals");
  await page.getByRole("button", { name: "Yıllık bakım", exact: true }).focus();
  await page.keyboard.press("ControlOrMeta+ArrowRight");
  await tab(page, "Liste");
  await expect(page.getByRole("row", { name: /Yıllık bakım/ })).toContainText("Kazanıldı");
  await tab(page, "Özet");
  await expect(page.getByText("₺293.000,00")).toBeVisible();
});

test.describe("sohbet", () => {
  const row = (page, name) => page.locator(".tv-inbox-row", { hasText: name });

  // Neyi: iletinin yazılması ve gönderilemezse yerinde kalması. Niçin: bağlantı koptu diye
  // kullanıcının yazdığı kaybolmamalıdır. Nasıl: iki satırlı ileti yazılır, gönderilemediği
  // görülür, yeniden denenir; boş ileti de sınanır.
  // What: a message is written and stays when it cannot be sent. Why: what the user wrote must not
  // be lost because the connection broke. How: a message of two lines is written, fails and is
  // tried again; an empty message is tried too.
  test("gönderilemeyen ileti yerinde kalır ve yeniden denenir", async ({ page }) => {
    await at(page, "chat");
    await expect(page.getByText("Yazışmak için bir sohbet seçin.")).toBeVisible();
    await expect(row(page, "Grace Field").locator(".tv-inbox-count")).toHaveText("2");
    await row(page, "Grace Field").press("Enter");
    const write = page.getByRole("textbox", { name: "İleti yazın" });
    await expect(write).toBeFocused();
    await expect(row(page, "Grace Field").locator(".tv-inbox-count")).toHaveCount(0);
    await expect(page.locator(".tv-talk-day")).toHaveText(["Dün", "Bugün"]);
    await page.keyboard.type("ilk");
    await page.keyboard.press("Shift+Enter");
    await page.keyboard.type("son");
    await page.keyboard.press("Enter");
    await expect(write).toHaveValue("");
    const sent = page.locator(".tv-talk li").last();
    await expect(sent.locator(".tv-bubble")).toHaveText("ilk\nson", { useInnerText: true });
    await expect(sent).toContainText("Gönderilemedi");
    await sent.getByRole("button", { name: "Yeniden dene" }).press("Enter");
    await expect(sent).toContainText("Okundu");
    await page.keyboard.press("Tab");
    await write.fill("   ");
    await expect(page.getByRole("button", { name: "Gönder", exact: true })).toBeDisabled();
  });

  // Neyi: yarım yazının sohbetine bağlı kalması ve listenin süzülmesi. Niçin: yazı başka sohbete
  // taşınırsa yanlış kişiye gider. Nasıl: yazı yarım bırakılıp başka sohbete geçilir ve dönülür;
  // sonra aranır ve okunmamışlar seçilir.
  // What: unfinished text stays with its chat and the list is filtered. Why: if the text moved to
  // another chat, it would go to the wrong person. How: a text is left unfinished, another chat is
  // opened and left; then a search is made and the unread ones are chosen.
  test("yarım kalan yazı durur, liste aranır ve daraltılır", async ({ page }) => {
    await at(page, "chat");
    await row(page, "Deniz Kaya").click();
    const write = page.getByRole("textbox", { name: "İleti yazın" });
    await write.fill("yarım");
    await row(page, "Satış ekibi").click();
    await expect(write).toHaveValue("");
    await row(page, "Deniz Kaya").click();
    await expect(write).toHaveValue("yarım");
    await page.locator(".tv-inbox").getByRole("searchbox").fill("YOLA");
    await expect(page.locator(".tv-inbox-name")).toHaveText(["Satış ekibi"]);
    await page.locator(".tv-inbox").getByRole("searchbox").fill("");
    await page.getByRole("radio", { name: "Okunmamış" }).check();
    // Açık sohbet, okunmuş olsa da listede kalır.
    // The open chat stays in the list even though it is read.
    await expect(page.locator(".tv-inbox-name")).toHaveText(["Grace Field", "Deniz Kaya"]);
  });

  // Neyi: yeni ileti gelince yazışmanın kayması. Niçin: eskileri okuyan kullanıcı her iletide sona
  // atılmamalıdır. Nasıl: sondayken ve yukarıdayken ileti gönderilir, kayma yeri okunur.
  // What: how the talk scrolls when a message comes. Why: a user reading older messages must not be
  // thrown to the end by every new one. How: messages are sent while at the end and while at the
  // top, and the scroll place is read.
  test("en sondayken yeni ileti görünür, yukarıdayken okunan yer değişmez", async ({ page }) => {
    await at(page, "chat");
    await row(page, "Grace Field").click();
    const write = page.getByRole("textbox", { name: "İleti yazın" });
    const talk = page.locator(".tv-talk");
    const left = () => talk.evaluate((one) => one.scrollHeight - one.scrollTop - one.clientHeight);
    for (let turn = 0; turn < 12; turn += 1) {
      await write.fill(`ileti ${turn}`);
      await write.press("Enter");
    }
    await expect(talk.locator(".tv-bubble").last()).toBeInViewport();
    await expect.poll(left).toBeLessThan(5);
    await talk.evaluate((one) => { one.scrollTop = 0; });
    await expect.poll(left).toBeGreaterThan(100);
    await write.fill("aşağıda");
    await write.press("Enter");
    await expect(talk.locator(".tv-bubble").last()).toHaveText("aşağıda");
    expect(await talk.evaluate((one) => one.scrollTop)).toBe(0);
  });
});

test.describe("e-posta", () => {
  const subjects = (page) => page.locator(".tv-inbox-subject");

  // Neyi: e-postanın okunması, yıldızlanması ve iki adımda silinmesi. Niçin: ilk silme geri
  // alınabilir, ikincisi alınamaz; yalnız ikincisi sormalıdır. Nasıl: e-posta açılır, sayaca
  // bakılır, silinir ve silinenlerden onaylanarak kaldırılır.
  // What: an email is read, starred and deleted in two steps. Why: the first delete can be taken
  // back and the second cannot, so only the second must ask. How: an email is opened, the counter
  // is read, it is deleted and then removed from the deleted ones after the question.
  test("açılan okunur, silinen silinenlere gider ve oradan kalkar", async ({ page }) => {
    await at(page, "mail");
    await expect(page.locator(".tv-mail-tools")).toContainText("Gelen (1)");
    await expect(subjects(page)).toHaveText(["Yeni yıl teklifi", "Müşteri ziyareti", "Eğitimi hazırla"]);
    await page.locator(".tv-inbox-row").first().press("Enter");
    await expect(page.locator(".tv-inbox-page h2")).toBeFocused();
    await expect(page.locator(".tv-mail-files")).toContainText("teklif-2026.pdf");
    await expect(page.locator(".tv-mail-tools")).not.toContainText("(1)");
    await page.getByRole("button", { name: "Yıldızla" }).click();
    await expect(page.getByRole("button", { name: "Yıldızla" })).toHaveAttribute("aria-pressed", "true");
    await page.getByRole("button", { name: "Sil", exact: true }).click();
    await expect(subjects(page)).toHaveText(["Müşteri ziyareti", "Eğitimi hazırla"]);
    await expect(page.getByText("Okumak için bir ileti seçin.")).toBeVisible();
    await page.getByRole("radio", { name: "Silinen" }).check();
    await page.locator(".tv-inbox-row").click();
    await page.getByRole("button", { name: "Sil", exact: true }).click();
    await page.getByRole("dialog", { name: "Yeni yıl teklifi silinsin mi?" })
      .getByRole("button", { name: "Sil", exact: true }).click();
    await expect(page.getByText("İleti yok")).toBeVisible();
  });

  // Neyi: dar ekranda e-postanın listenin yerinde açılması. Niçin: geri dönünce odak listede
  // kalmazsa kullanıcı nerede olduğunu yeniden arar. Nasıl: telefon genişliğinde e-posta açılır,
  // geri dönülür ve odağa bakılır.
  // What: on a narrow screen an email opens in place of the list. Why: if the focus did not return
  // to the list, the user would have to find the place again. How: at phone width an email is
  // opened, the user goes back and the focus is looked at.
  test("dar ekranda ileti listenin yerinde açılır, ok geri döner", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 800 });
    await at(page, "mail");
    await expect(page.locator(".tv-inbox-page")).toBeHidden();
    await page.locator(".tv-inbox-row").first().click();
    await expect(page.locator(".tv-inbox-list")).toBeHidden();
    await page.getByRole("button", { name: "Geri" }).press("Enter");
    await expect(page.locator(".tv-inbox-row").first()).toBeFocused();
  });
});

test.describe("notlar", () => {
  const titles = (page) => page.locator(".tv-memo h4");

  // Neyi: notun bütün işleri. Niçin: yapılacaklar düzenlenirken işaretler silinirse kullanıcı neyi
  // bitirdiğini unutur. Nasıl: not eklenir, bir satırı işaretlenip listesi değiştirilir,
  // sabitlenir, arşivlenir ve onaylanarak silinir.
  // What: everything done with a note. Why: if the marks were lost while the list is edited, the
  // user would forget what is finished. How: a note is added, one line is marked and the list is
  // changed, and the note is pinned, archived and deleted after the question.
  test("not eklenir, işaretlenir, sabitlenir ve arşivlenir", async ({ page }) => {
    await at(page, "notes");
    await expect(titles(page)).toHaveText(["Bu hafta", "Sunucuyu taşı", "Haftalık toplantı"]);
    const call = page.getByRole("checkbox", { name: "Telefon görüşmesi" });
    await call.press("Space");
    await expect(call).toBeChecked();

    await page.getByRole("button", { name: "Not ekle" }).press("Enter");
    const form = page.getByRole("dialog", { name: "Not", exact: true });
    await expect(form.getByRole("button", { name: "Kaydet" })).toBeDisabled();
    await form.getByLabel("Başlık").fill("Alışveriş");
    await form.getByLabel("Yapılacaklar").fill("Kâğıt\n\nKalem");
    await form.getByRole("button", { name: "Kaydet" }).click();
    const own = page.locator(".tv-memo", { hasText: "Alışveriş" });
    await expect(own.getByRole("checkbox")).toHaveCount(2);

    await own.getByRole("checkbox", { name: "Kâğıt" }).press("Space");
    await own.locator("h4").click();
    await form.getByLabel("Yapılacaklar").fill("Kâğıt\nSilgi");
    await form.getByRole("button", { name: "Kaydet" }).click();
    await expect(own.getByRole("checkbox", { name: "Kâğıt" })).toBeChecked();
    await expect(own.getByRole("checkbox", { name: "Silgi" })).not.toBeChecked();

    await own.getByRole("button", { name: "Sabitle" }).click();
    await expect(form).toBeHidden();
    await expect(page.locator(".tv-notes-part").first().locator("h4")).toHaveText(["Alışveriş", "Bu hafta"]);
    await own.getByRole("button", { name: "Arşivle" }).click();
    await expect(own).toHaveCount(0);
    await page.getByRole("radio", { name: "Arşiv" }).check();
    await expect(titles(page)).toHaveText(["Alışveriş", "Fuar"]);
    await own.getByRole("button", { name: "Sil", exact: true }).click();
    await page.getByRole("dialog", { name: "Alışveriş silinsin mi?" })
      .getByRole("button", { name: "Sil", exact: true }).click();
    await expect(titles(page)).toHaveText(["Fuar"]);
  });

  // Neyi: notların aranması ve etikete göre süzülmesi. Niçin: boş kalan ekran nedenini söylemezse
  // notlar silinmiş sanılır. Nasıl: etiket seçilir, büyük harfle aranır, sonra sonuçsuz bir söz
  // yazılır.
  // What: notes are searched and filtered by label. Why: if an empty screen did not say why, the
  // notes would be thought deleted. How: a label is chosen, a search in capitals is made, then a
  // word without results is written.
  test("notlar aranır ve etikete daraltılır", async ({ page }) => {
    await at(page, "notes");
    const labels = page.getByLabel("Etiketler");
    await expect(labels.locator("option:checked")).toHaveText("Bütün etiketler");
    await labels.selectOption({ label: "Bilgi işlem" });
    await expect(titles(page)).toHaveText(["Sunucuyu taşı"]);
    await labels.selectOption({ label: "Bütün etiketler" });
    await page.locator(".tv-notes-tools").getByRole("searchbox").fill("SÖZLEŞME");
    await expect(titles(page)).toHaveText(["Bu hafta"]);
    await page.locator(".tv-notes-tools").getByRole("searchbox").fill("yokböyle");
    await expect(page.getByText("Not yok")).toBeVisible();
  });
});

for (const lang of ["tr", "ar"]) {
  // Neyi: kayan kartların iki yönde gezilmesi. Niçin: sağdan sola dilde kaydırma eksiye gider;
  // hesap yanlışsa düğmeler ters çalışır. Nasıl: sonraki, nokta ve önceki düğmelerine basılır,
  // görünen kart ve uçta kapanan düğme okunur.
  // What: sliding cards are walked in both directions. Why: in a right to left language the scroll
  // goes negative, and with a wrong sum the buttons work backwards. How: the next button, a dot and
  // the previous button are pressed; the card seen and the button closed at the end are read.
  test(`kayan kartlar düğmeyle ve noktayla gezilir, sonda durur: ${lang}`, async ({ page }) => {
    await at(page, "parts", `lang=${lang}`);
    await page.locator("#parts-3").click();
    const slides = page.locator(".tv-slide");
    const [, back, next] = await page.locator(".tv-slides-foot .tv-button").all();
    await slides.first().scrollIntoViewIfNeeded();
    await expect(back).toBeDisabled();
    await next.click();
    await expect(slides.nth(1)).toBeInViewport({ ratio: 0.9 });
    await page.locator(".tv-dot").nth(2).click();
    await expect(slides.nth(2)).toBeInViewport({ ratio: 0.9 });
    await expect(page.locator(".tv-dot").nth(2)).toHaveAttribute("aria-current", "true");
    await expect(next).toBeDisabled();
    await back.click();
    await expect(slides.nth(1)).toBeInViewport({ ratio: 0.9 });
  });
}

// Neyi: kartların yan yana durması ve kendiliğinden geçmesi. Niçin: okunurken veya durdurulduktan
// sonra geçen kart yazıyı kullanıcının elinden alır. Nasıl: geniş ekranda geçiş beklenir, sonra fare
// kartın üstünde bekletilir ve durdurma düğmesine basılıp uzaklaştırılır.
// What: cards stand side by side and move by themselves. Why: a card that moves while it is read or
// after it was stopped takes the text away from the user. How: the move is waited for on a wide
// screen, then the mouse waits over the card, presses the stop button and leaves.
test("kartlar yan yana durur, kendiliğinden geçer, üstünde bekler ve durdurulur", async ({ page }) => {
  await page.setViewportSize({ width: 1900, height: 900 });
  test.slow();
  await at(page, "parts");
  await page.locator("#parts-3").click();
  const [slides, dots] = [page.locator(".tv-slide"), page.locator(".tv-dot")];
  await expect(dots).toHaveCount(2);
  await expect(slides.nth(1)).toBeInViewport({ ratio: 0.9 });
  const shows = (part) => expect(dots.nth(part)).toHaveAttribute("aria-current", "true");
  await shows(0);
  await expect(dots.nth(1)).toHaveAttribute("aria-current", "true", { timeout: 9000 });
  await expect(slides.nth(2)).toBeInViewport({ ratio: 0.9 });
  await slides.nth(2).hover();
  await page.waitForTimeout(6500);
  await shows(1);
  await page.getByRole("button", { name: "Kartları durdur" }).click();
  await page.mouse.move(0, 0);
  await page.waitForTimeout(6500);
  await shows(1);
  await expect(page.getByRole("button", { name: "Kartları oynat" })).toBeVisible();
});

// Neyi: yardımda arama ve bize yazın formu. Niçin: yanıtta geçen söz bulunamazsa kullanıcı boş yere
// yazar; formdaki eksik alan söylenmezse ileti gönderilmiş sanılır. Nasıl: yalnız yanıtta geçen söz
// aranır, sonra form önce boş, ardından dolu gönderilir.
// What: searching in the help and the form for writing to us. Why: if words in an answer are not
// found the user writes for nothing, and if a missing field is not told the message is thought sent.
// How: words found only in an answer are searched, then the form is sent empty and then filled.
test("yardımda yanıt aranır, bize yazılır", async ({ page }) => {
  await at(page, "help");
  await page.locator("#help").getByRole("searchbox").fill("BİLDİRİMDEKİ");
  await expect(page.locator("#help summary")).toHaveText(["Sildiğim kaydı geri getirebilir miyim?"]);
  await expect(page.getByText("Geri al", { exact: false })).toBeVisible();
  await page.getByRole("button", { name: "Bize yazın", exact: true }).click();
  const form = page.locator("form:has(#write-us-name)");
  const send = form.getByRole("button", { name: "Gönder" });
  await send.click();
  await expect(form.getByLabel("Ad soyad")).toBeFocused();
  await form.getByLabel("Ad soyad").fill("Ada Brook");
  await form.getByLabel("E-posta").fill("ada@example.com");
  await form.getByLabel("Konu").selectOption({ label: "Öneri" });
  await form.getByLabel("İletiniz").fill("Takvim çok işime yaradı.");
  await form.getByLabel("Bilgilerimin").check();
  await send.click();
  await expect(page.getByText("İletiniz gönderildi.")).toBeVisible();
  await expect(form.getByLabel("Ad soyad")).toHaveValue("");
});

// Neyi: satış teklifinin toplamı. Niçin: yanlış toplam müşteriye yanlış fiyat verir. Nasıl: ürün
// değiştirilir ve listedeki fiyatın geldiğine bakılır; miktar yazılır, satır eklenir ve silinir.
// What: the total of the sales quote. Why: a wrong total gives the customer a wrong price. How: the
// product is changed and its price from the list is looked at; a quantity is written, and a line is
// added and removed.
test("teklifin tutarı yazdıkça değişir", async ({ page }) => {
  await at(page, "quote");
  const line = (name) => page.getByRole("group", { name, exact: true });
  const totals = page.locator(".quote-totals dd");
  await expect(totals).toHaveText(["₺1.658,00", "₺331,60", "₺1.989,60"]);
  await line("1. satır").getByLabel("Ürün").selectOption({ label: "Çaydanlık" });
  await expect(line("1. satır").getByLabel("Fiyat")).toHaveValue("1.249,50");
  await line("1. satır").getByLabel("Miktar").fill("2");
  await expect(line("1. satır").locator("output")).toHaveText("₺2.499,00");
  await page.getByRole("button", { name: "Satır ekle" }).click();
  await expect(line("3. satır")).toBeVisible();
  await line("2. satır").getByRole("button", { name: "Satırı sil" }).click();
  await expect(line("3. satır")).toHaveCount(0);
  await expect(totals).toHaveText(["₺2.499,00", "₺499,80", "₺2.998,80"]);
});
