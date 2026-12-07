// zork comment
import("stdfaust.lib");
zork_gain = hslider("zork string", 0.5, 0, 1, 0.01);
process = _ * zork_gain;
