.PRECIOUS: inputs/%.input inputs/%.example %/ %/Cargo.toml day%/description.md skel_%

inputs/%.example:
	echo "Pull example from clip? :"
	read q;
	test ' "$q" == "y" ' && copyq read 0 > $@

inputs/%.input:
	read q; # Pull example from clip? :
	test ' "$q" == "y" ' && copyq read 0 > $@
# I.e. skel_day2
%/Cargo.toml: 
	# "Creating directory"
	mkdir -p $*
	cp -r .skel/* $*/
	find $* -type f -exec sed -i "s/{{DAY}}/$*/" {} + ;

day%/description.md:
	mkdir -p day$*
	curl "https://adventofcode.com/2026/day/$*" | pandoc -f html -t markdown > day$*/description.md
	sed -i 's/\\\([-"]\)/\1/g' day$*/description.md
	sed -i "s/\\\\'/'/g" day$*/description.md



skel_%: %/description.md %/Cargo.toml 
	# Ran
	echo "Skeleton of day $*"

