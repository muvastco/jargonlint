# zork build rules
ZORK_VALUE := zork text
zork_target: zork_dep
	echo "zork message"
zork_dep:
	@echo $(ZORK_VALUE)
