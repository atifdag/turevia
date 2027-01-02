# Sunucuyu kuran kişinin gördüğü cümleler.
# The sentences the person who installs the server sees.

failed = تعذر بدء التطبيق. الإعدادات التي يجب تصحيحها:
missing = { $name }: لم تُعطَ قيمة.
wrong = { $name }: القيمة «{ $found }» غير صالحة، يجب أن تكون { $expected }. المكان: { $place }
wrong_secret = { $name }: القيمة السرية غير صالحة، يجب أن تكون { $expected }. المكان: { $place }
secret_on_command_line = { $name }: لا تُعطى القيمة السرية في سطر الأوامر لأن مستخدمي الحاسوب الآخرين قد يرونها. أعطها في البيئة أو في ملف.
unreadable = تعذرت قراءة { $place }: { $reason }
broken_file = تعذرت قراءة السطر { $line } من { $place }: { $reason }
unknown = لا يوجد إعداد باسم { $name }، فأُهمل. المكان: { $place }
command_line = سطر الأوامر
environment = متغير البيئة { $name }
file = الملف { $name }
service = خدمة الأسرار
expect_text = نصًا
expect_range = عددًا صحيحًا من { $least } إلى { $most }
expect_yes_no = true أو false
expect_duration = مدة مثل 30s أو 5m أو 2h
expect_choice = واحدًا مما يلي: { $choices }
sample_heading = ملف إعدادات نموذجي. أزل العلامة من بداية السطر الذي تريد تغييره.
sample_expected = القيمة: { $expected }.
sample_required = مطلوب.
sample_secret = سري. بدلًا من كتابته هنا أعطه بمتغير البيئة { $name }، أو اكتب مكان الملف الذي يحمله في سطر { $file }.
schema_old = إصدار قاعدة البيانات { $found } والتطبيق ينتظر { $wanted }. أوقف التطبيق وشغّل الأمر الذي يحدّث الجداول.
schema_new = إصدار قاعدة البيانات { $found } والتطبيق لا يعرف إلا الإصدار { $wanted }. ثبّت الإصدار الجديد من التطبيق.
schema_busy = يجري تحديث آخر على قاعدة البيانات هذه. لم يتغير شيء؛ حاول مرة أخرى عند انتهاء الآخر.
schema_failed = تعذر انتقال قاعدة البيانات إلى الإصدار { $version } وأُلغي ما تم: { $reason }
