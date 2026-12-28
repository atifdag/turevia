basket = Basket
price = Price
tax = Tax included
items = { $count ->
    [0] Your basket is empty
    [one] { $count } item
   *[other] { $count } items
}
