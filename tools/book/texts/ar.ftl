basket = السلة
price = السعر
tax = يشمل الضريبة
items = { $count ->
    [0] سلتك فارغة
    [one] منتج واحد
    [two] منتجان
    [few] { $count } منتجات
    [many] { $count } منتجًا
   *[other] { $count } منتج
}
