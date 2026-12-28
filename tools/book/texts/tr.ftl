basket = Sepet
price = Fiyat
tax = Vergi dahildir
items = { $count ->
    [0] Sepetiniz boş
   *[other] { $count } ürün
}
