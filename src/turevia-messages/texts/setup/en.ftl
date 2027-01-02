# Sunucuyu kuran kişinin gördüğü cümleler.
# The sentences the person who installs the server sees.

failed = The app could not start. Settings to correct:
missing = { $name }: no value is given.
wrong = { $name }: “{ $found }” is not valid, it must be { $expected }. Found in: { $place }
wrong_secret = { $name }: the secret value is not valid, it must be { $expected }. Found in: { $place }
secret_on_command_line = { $name }: a secret value is not given on the command line, because other users of the computer can see it. Give it in the environment or in a file.
unreadable = Could not read { $place }: { $reason }
broken_file = Could not read line { $line } of { $place }: { $reason }
unknown = There is no setting named { $name }; it is ignored. Found in: { $place }
command_line = the command line
environment = the environment variable { $name }
file = the file { $name }
service = the secret service
expect_text = text
expect_range = a whole number from { $least } to { $most }
expect_yes_no = true or false
expect_duration = a duration such as 30s, 5m or 2h
expect_choice = one of these: { $choices }
sample_heading = Sample settings file. Remove the mark at the start of a line you want to change.
sample_expected = Value: { $expected }.
sample_required = Required.
sample_secret = Secret. Instead of writing it here, give it with the environment variable { $name }, or write the place of the file that holds it on the { $file } line.
schema_old = The database is at version { $found }, the app expects { $wanted }. Stop the app and run the command that updates the tables.
schema_new = The database is at version { $found }, the app knows only version { $wanted }. Install the new version of the app.
schema_busy = Another update is running on this database. Nothing was changed; try again when the other one ends.
schema_failed = The database could not move to version { $version } and what was done was undone: { $reason }
