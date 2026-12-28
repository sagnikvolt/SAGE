// name: Butterfly Grove
// shelves: Nature, Adventure
// day: Morning, Afternoon
// effort: 253
// colours: 12301c fdfbe8 4f9dff c9d85a
// night: yes
// dial: 1
// clock: 0.180 0.150
// widgets: 0.16
// stamp: 6
#define FOCUS .62
static const float DOWN=756;
#define FRONDS 18
static const float4 FROND_AT[18]={float4(949,1192,87,150),float4(297,1192,122,193),float4(222,1391,83,123),float4(0,1192,295,197),float4(1394,1192,124,138),float4(1038,1192,354,142),float4(1361,1391,81,94),float4(1559,1521,80,48),float4(923,1521,86,58),float4(1444,1391,119,94),float4(145,1521,110,87),float4(574,1521,108,68),float4(257,1521,204,85),float4(421,1192,94,186),float4(829,1192,118,154),float4(1565,1391,87,78),float4(555,1391,214,116),float4(1179,1612,61,31)};
static const float4 FROND_ON[18]={float4(-6,313,72,470),float4(69,284,72,470),float4(-6,412,2,425),float4(20,404,50,590),float4(170,535,170,545),float4(47,483,60,640),float4(-6,664,0,690),float4(32,645,62,652),float4(59,677,66,704),float4(-6,806,4,850),float4(29,780,50,795),float4(51,764,60,772),float4(-6,734,8,800),float4(437,310,520,486),float4(535,327,535,490),float4(546,401,545,484),float4(562,366,570,492),float4(583,465,570,492)};
#define BLADES 9
static const float4 BLADE_AT[9]={float4(0,1521,143,89),float4(818,1521,103,59),float4(0,1391,220,128),float4(1367,1521,146,51),float4(1400,1612,106,30),float4(1237,1391,122,105),float4(684,1521,132,62),float4(307,1391,246,122),float4(892,1391,230,113)};
static const float4 BLADE_ON[9]={float4(1381,524,1500,548),float4(1531,648,1545,690),float4(923,724,1118,750),float4(1068,686,1196,708),float4(1108,733,1204,746),float4(1187,649,1211,728),float4(1538,789,1560,816),float4(1173,820,1378,850),float4(1440,829,1478,874)};
#define LEAFS 44
static const float4 LEAF_AT[44]={float4(919,1662,43,23),float4(852,1662,30,24),float4(1242,1612,35,31),float4(655,1612,32,36),float4(361,1662,41,28),float4(234,1612,48,44),float4(742,1662,39,25),float4(1634,1612,30,29),float4(1508,1612,45,30),float4(964,1662,35,22),float4(77,1612,37,45),float4(416,1612,31,39),float4(1641,1521,23,38),float4(614,1662,40,26),float4(783,1662,35,25),float4(932,1612,51,33),float4(116,1612,41,45),float4(284,1612,30,43),float4(111,1662,50,29),float4(1555,1612,32,30),float4(351,1612,27,40),float4(1001,1662,36,21),float4(689,1612,60,36),float4(316,1612,33,42),float4(573,1612,49,38),float4(751,1612,41,36),float4(380,1612,34,40),float4(1589,1612,43,30),float4(445,1662,37,27),float4(404,1662,39,28),float4(163,1662,35,29),float4(484,1662,34,27),float4(1279,1612,38,31),float4(1319,1612,30,31),float4(449,1612,37,39),float4(520,1662,49,27),float4(848,1612,30,35),float4(1351,1612,47,31),float4(1609,1192,40,56),float4(1114,1612,63,32),float4(624,1612,29,37),float4(1515,1521,42,51),float4(0,1662,43,30),float4(45,1662,64,30)};
static const float4 LEAF_ON[44]={float4(561,18,583,22),float4(596,22,610,26),float4(627,-2,643,3),float4(634,37,650,41),float4(718,11,735,14),float4(779,-6,800,2),float4(767,73,785,74),float4(809,65,822,71),float4(703,117,725,120),float4(681,145,698,148),float4(697,146,715,152),float4(734,135,748,139),float4(775,135,786,143),float4(791,114,810,117),float4(852,116,870,120),float4(890,91,915,97),float4(907,5,928,6),float4(926,92,940,100),float4(950,104,975,108),float4(896,127,910,132),float4(935,146,948,151),float4(953,152,968,156),float4(1039,32,1062,40),float4(1034,69,1048,74),float4(1055,58,1077,65),float4(1106,9,1122,11),float4(1143,4,1160,8),float4(1273,2,1290,4),float4(1329,-6,1345,-3),float4(1258,97,1280,95),float4(1288,78,1308,80),float4(1310,93,1325,97),float4(1331,78,1350,84),float4(1372,66,1384,69),float4(1402,33,1420,37),float4(1413,21,1440,28),float4(1399,6,1415,11),float4(233,4,255,4),float4(258,17,278,24),float4(286,18,318,19),float4(107,105,120,106),float4(155,84,175,89),float4(187,85,210,88),float4(53,174,85,178)};
#define BLOOMS 22
static const float4 BLOOM_AT[22]={float4(200,1662,72,29),float4(159,1612,73,45),float4(880,1612,50,35),float4(1011,1521,78,56),float4(1292,1521,73,52),float4(656,1662,42,26),float4(794,1612,52,36),float4(0,1612,75,48),float4(488,1612,83,39),float4(463,1521,109,76),float4(985,1612,50,33),float4(1037,1612,75,33),float4(1160,1521,130,53),float4(1091,1521,67,56),float4(884,1662,33,24),float4(571,1662,41,27),float4(700,1662,40,26),float4(1078,1662,30,19),float4(274,1662,42,29),float4(318,1662,41,29),float4(1039,1662,37,21),float4(820,1662,30,25)};
static const float4 BLOOM_ON[22]={float4(1553,385,1588,412),float4(1496,408,1530,450),float4(1439,445,1465,476),float4(1588,433,1628,480),float4(1510,458,1543,506),float4(1529,530,1551,554),float4(1496,556,1521,589),float4(1591,585,1628,630),float4(1248,749,1287,785),float4(1080,783,1140,858),float4(1170,804,1202,841),float4(972,854,1011,884),float4(1051,885,1119,947),float4(1599,701,1632,762),float4(856,676,871,696),float4(906,666,927,690),float4(960,647,981,669),float4(938,639,953,655),float4(941,510,961,533),float4(85,622,105,647),float4(1005,620,1023,638),float4(1037,609,1051,629)};
#define BIGS 1
static const float4 BIG_AT[1]={float4(517,1192,310,184)};
static const float4 BIG_ON[1]={float4(1274,645,1440,800)};
static const int FROND_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,2,4,5,6,8,10,11,11,11,11,11,11,11,11,11,11,15,18,20,22,24,28,31,32,32,32,32,32,32,32,32,32,37,42,46,50,53,58,62,63,63,63,63,63,63,63,63,63,67,71,74,78,80,82,83,83,83,83,83,83,83,83,83,83,89,95,99,102,103,103,103,103,103,103,103,103,103,103,103,103,109,114,115,115,115,115,115,115,115,115,115,115,115,115,115,115,119,123,124,124,124,124,124,124,124,124,124,124,124,124,124,124};
static const int FROND_IN[124]={0,1,0,1,1,13,13,14,13,14,14,0,1,2,3,0,1,3,1,3,3,13,13,14,13,14,15,16,14,15,16,16,0,1,2,3,5,0,1,3,4,5,1,3,4,5,3,4,5,13,5,13,14,13,14,15,16,17,14,15,16,17,16,2,3,5,7,3,4,5,7,3,4,5,3,4,5,13,5,13,13,17,17,3,5,6,7,8,12,3,4,5,7,8,12,3,4,5,12,3,4,5,5,6,8,9,10,11,12,8,9,10,11,12,12,9,10,11,12,9,10,11,12,12};
static const int BLADE_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,2,2,2,2,2,2,2,2,2,2,2,2,2,3,4,5,7,8,8,8,8,8,8,8,8,8,9,10,13,17,18,19,21,22,22,22,22,22,22,22,22,22,23,24,27,32,34,36,39,42,42,42,42,42,42,42,42,42,43,44,45,47,48,50,52,54};
static const int BLADE_IN[54]={0,0,5,5,0,0,1,1,2,2,2,3,4,2,3,4,5,5,0,0,1,1,2,2,2,3,4,2,3,4,5,7,5,7,7,8,1,6,8,1,6,8,2,2,2,2,7,7,7,8,6,8,6,8};
static const int LEAF_GO[145]={0,1,5,10,12,12,16,22,29,38,46,51,55,62,69,71,71,73,77,79,79,79,79,83,92,101,109,111,112,117,120,120,120,121,122,122,122,122,122,123,124,125,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126,126};
static const int LEAF_IN[126]={40,37,40,41,42,37,38,39,41,42,38,39,0,1,2,3,0,1,2,3,4,8,4,5,6,7,8,13,14,5,7,13,14,15,16,17,18,19,15,16,17,18,19,22,23,24,22,23,24,25,26,25,26,27,29,27,28,29,30,31,32,33,28,31,32,33,34,35,36,34,35,40,43,40,41,42,43,41,42,8,9,10,11,6,7,8,9,10,11,12,13,14,7,13,14,15,17,18,19,20,21,15,17,18,19,20,21,23,24,23,24,29,29,30,31,32,33,31,32,33,43,43,10,10,20,20};
static const int BLOOM_GO[145]={0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,2,5,5,5,5,5,5,5,5,5,6,7,7,7,7,8,13,18,19,20,20,20,20,20,20,20,23,28,30,30,30,30,33,37,38,39,39,39,39,39,39,40,44,49,51,52,53,54,54,56,56,56,56,56,56,56,56,56,56,57,59,62,63,64,64,65,65,65,65,65,65,65,65,65,65,67,70,73,73,73,73,73};
static const int BLOOM_IN[73]={0,1,0,1,3,18,18,2,0,1,2,4,5,0,1,3,4,5,19,19,16,17,18,16,17,18,20,21,20,21,4,5,6,4,5,6,7,19,19,14,14,15,16,17,15,16,17,20,21,20,21,8,8,8,7,13,11,9,11,8,9,10,8,8,13,11,12,9,11,12,9,10,12};
#define BODY V(771,1391),V(119,116),DOWN
#define BODY_ 771,1391,119,116
#define UPHEAD V(1520,1192),V(87,136),DOWN
#define UPHEAD_ 1520,1192,87,136
#define LOWHEAD V(1124,1391),V(111,113),DOWN
#define LOWHEAD_ 1124,1391,111,113
static const float4 KEY[94]={float4(0.2,1780,300,0.459),float4(1.8,1650,250,0.405),float4(3.8,1500,330,0.3915),float4(6,1575,350,0.378),float4(8,1530,418,0.3645),float4(14.5,1530,418,0.3645),float4(15.8,1600,375,0.378),float4(17,1660,400,0.378),float4(18,1628,446,0.378),float4(23,1628,446,0.378),float4(25,1560,300,0.405),float4(26.5,1650,240,0.4455),float4(28.5,1790,180,0.486),float4(18,1060,1030,0.54),float4(19.6,1000,890,0.486),float4(20.6,1190,800,0.4455),float4(22,1134,810,0.4185),float4(30,1134,810,0.4185),float4(31.4,1010,740,0.405),float4(33,860,800,0.4185),float4(34,780,720,0.3915),float4(36,742,790,0.3915),float4(40.5,742,790,0.3915),float4(42,640,880,0.459),float4(43.5,690,930,0.513),float4(46,520,1050,0.6075),float4(30,-110,690,0.378),float4(31.6,90,760,0.3645),float4(33,240,650,0.3375),float4(34.4,420,690,0.3105),float4(36,398,804,0.297),float4(47,398,804,0.297),float4(49.4,380,760,0.3105),float4(52,230,790,0.351),float4(55,190,660,0.3645),float4(58.5,-120,640,0.405),float4(43,470,300,0.0345),float4(44.6,520,370,0.1215),float4(46,450,520,0.189),float4(47.5,610,640,0.2565),float4(49,540,730,0.3105),float4(50.5,545,842,0.3375),float4(51.3,590,780,0.324),float4(52.5,600,690,0.297),float4(54,860,610,0.243),float4(55.5,900,470,0.1755),float4(57,1040,420,0.1215),float4(59.5,1110,300,0.0345),float4(0.3,1420,110,0.0345),float4(3,1300,200,0.1215),float4(7,1350,300,0.1755),float4(9,1220,265,0.2025),float4(13,1180,300,0.2025),float4(17,1265,250,0.216),float4(21,1200,320,0.2025),float4(24,1150,270,0.2025),float4(26,1010,360,0.2295),float4(27.5,870,300,0.2565),float4(30,634,390,0.27),float4(38,634,390,0.27),float4(39.4,570,290,0.243),float4(41,760,290,0.2025),float4(43,700,200,0.108),float4(45,640,150,0.0345),float4(0.6,900,150,0.0345),float4(4,1010,260,0.1215),float4(7.5,1100,210,0.162),float4(9,1220,265,0.2025),float4(13,1180,300,0.2025),float4(17,1265,250,0.216),float4(21,1200,320,0.2025),float4(24,1150,270,0.2025),float4(25.5,1270,200,0.1755),float4(27,1170,150,0.1485),float4(29,980,230,0.135),float4(31,840,190,0.1215),float4(33,740,250,0.1215),float4(35,660,200,0.069),float4(37,600,220,0.0345),float4(19,815,215,0.046),float4(21,800,250,0.1215),float4(23,900,330,0.1485),float4(24.5,860,440,0.2025),float4(26,1010,430,0.243),float4(27.5,930,520,0.2835),float4(29,1040,490,0.297),float4(30.5,985,570,0.3105),float4(43.5,985,570,0.3105),float4(46,1100,500,0.2835),float4(48.5,1250,420,0.243),float4(51,1300,310,0.1755),float4(54,1300,240,0.1215),float4(57,1340,190,0.0945),float4(59.8,1370,140,0.023)};
static const int FIRST[8]={0,13,26,36,48,64,79,94};
static const float4 BOX[420]={float4(1564,103,1936,476),float4(1492,93,1863,436),float4(1403,98,1774,456),float4(1360,144,1682,491),float4(1361,183,1671,496),float4(1400,192,1709,504),float4(1422,203,1709,541),float4(1399,245,1686,568),float4(1399,275,1660,568),float4(1399,275,1660,568),float4(1399,275,1660,568),float4(1399,275,1660,568),float4(1399,275,1660,568),float4(1399,275,1660,568),float4(1399,261,1678,568),float4(1415,228,1745,556),float4(1477,228,1794,554),float4(1493,253,1794,600),float4(1493,299,1762,600),float4(1493,299,1762,600),float4(1493,299,1762,600),float4(1493,299,1762,600),float4(1493,299,1762,600),float4(1454,237,1762,600),float4(1418,145,1730,545),float4(1418,93,1762,461),float4(1463,53,1839,425),float4(1527,17,1916,399),float4(1592,1,1950,376),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(880,833,1239,1229),float4(831,756,1239,1229),float4(826,673,1228,1132),float4(908,629,1347,1028),float4(988,630,1341,975),float4(988,651,1279,975),float4(988,651,1279,975),float4(988,651,1279,975),float4(988,651,1279,975),float4(988,651,1279,975),float4(988,651,1279,975),float4(988,651,1279,975),float4(988,651,1279,975),float4(910,598,1279,975),float4(810,585,1196,922),float4(714,603,1096,965),float4(642,569,1005,965),float4(613,569,917,912),float4(604,603,889,947),float4(604,639,879,947),float4(604,639,879,947),float4(604,639,879,947),float4(604,639,879,947),float4(573,638,880,972),float4(483,650,861,1056),float4(481,708,848,1099),float4(490,729,862,1149),float4(409,757,845,1208),float4(325,794,785,1265),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(-244,543,24,1090),float4(-244,543,148,1090),float4(-114,597,262,1037),float4(5,516,362,1120),float4(117,514,500,1122),float4(265,542,542,1096),float4(286,614,539,1025),float4(286,683,509,957),float4(286,683,509,957),float4(286,683,509,957),float4(286,683,509,957),float4(286,683,509,957),float4(286,683,509,957),float4(286,683,509,957),float4(286,683,509,957),float4(286,683,509,957),float4(286,683,509,957),float4(286,683,509,957),float4(286,665,512,974),float4(276,639,512,1000),float4(233,634,505,1005),float4(162,636,469,1001),float4(103,652,406,984),float4(88,614,356,1021),float4(87,559,346,1076),float4(59,517,345,1117),float4(-14,499,320,1134),float4(-111,492,252,1140),float4(-213,488,162,1143),float4(-257,485,66,1145),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(432,261,507,357),float4(432,261,563,409),float4(434,281,582,494),float4(368,335,569,621),float4(368,432,659,717),float4(471,502,713,796),float4(424,557,706,1090),float4(415,604,656,1066),float4(416,679,694,990),float4(453,600,710,1070),float4(467,548,784,1091),float4(572,505,956,789),float4(763,422,975,726),float4(803,370,1016,615),float4(871,353,1102,539),float4(977,318,1129,502),float4(1024,280,1140,446),float4(1055,263,1146,387),float4(1278,9,1519,260),float4(1215,26,1490,303),float4(1175,50,1446,344),float4(1172,71,1432,377),float4(1176,97,1458,410),float4(1194,122,1483,439),float4(1210,142,1490,459),float4(1145,136,1489,460),float4(1073,111,1431,448),float4(1049,111,1366,437),float4(1036,117,1343,450),float4(1030,130,1329,462),float4(1030,142,1326,466),float4(1033,136,1343,466),float4(1048,117,1372,458),float4(1075,99,1401,441),float4(1101,92,1415,425),float4(1109,92,1415,431),float4(1093,105,1409,453),float4(1072,129,1390,475),float4(1053,153,1367,486),float4(1041,153,1346,486),float4(1029,126,1335,473),float4(1003,115,1323,446),float4(939,116,1296,485),float4(855,157,1241,534),float4(758,147,1164,534),float4(652,129,1077,494),float4(530,140,978,544),float4(468,187,858,575),float4(468,215,799,575),float4(468,215,799,575),float4(468,215,799,575),float4(468,215,799,575),float4(468,215,799,575),float4(468,215,799,575),float4(468,215,799,575),float4(468,215,799,575),float4(413,148,799,575),float4(407,120,788,497),float4(480,124,906,462),float4(612,108,908,456),float4(579,76,880,401),float4(559,60,820,340),float4(541,49,780,302),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(800,49,1015,286),float4(810,59,1056,333),float4(836,91,1096,376),float4(862,119,1134,404),float4(885,122,1161,406),float4(906,97,1185,401),float4(924,74,1215,382),float4(947,69,1278,381),float4(999,77,1366,431),float4(1073,111,1370,446),float4(1057,126,1367,458),float4(1038,138,1351,465),float4(1032,145,1332,467),float4(1033,136,1343,466),float4(1048,117,1372,458),float4(1075,99,1401,441),float4(1101,92,1415,425),float4(1109,92,1415,431),float4(1093,105,1409,453),float4(1072,129,1390,475),float4(1053,153,1367,486),float4(1029,160,1346,487),float4(1005,142,1323,481),float4(1000,116,1299,462),float4(1003,76,1380,436),float4(1097,35,1409,385),float4(1038,12,1391,333),float4(945,13,1301,339),float4(852,55,1204,377),float4(778,81,1107,378),float4(715,61,1030,357),float4(662,61,964,364),float4(615,92,910,394),float4(580,107,864,394),float4(550,88,814,364),float4(524,88,769,330),float4(501,99,733,339),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(1,1,0,0),float4(774,172,855,275),float4(748,172,856,301),float4(736,175,862,332),float4(737,183,916,369),float4(785,213,969,419),float4(784,255,971,509),float4(773,324,993,551),float4(815,324,1106,550),float4(847,325,1107,619),float4(822,382,1067,649),float4(849,368,1151,643),float4(887,369,1152,685),float4(869,427,1115,705),float4(869,444,1100,705),float4(869,444,1100,705),float4(869,444,1100,705),float4(869,444,1100,705),float4(869,444,1100,705),float4(869,444,1100,705),float4(869,444,1100,705),float4(869,444,1100,705),float4(869,444,1100,705),float4(869,444,1100,705),float4(869,444,1100,705),float4(869,444,1100,705),float4(869,441,1106,705),float4(879,415,1151,698),float4(929,383,1207,666),float4(992,358,1265,627),float4(1059,331,1324,593),float4(1127,299,1359,556),float4(1174,260,1373,511),float4(1203,227,1377,456),float4(1222,204,1377,407),float4(1230,188,1374,373),float4(1231,173,1366,346),float4(1237,158,1370,322),float4(1251,145,1382,301),float4(1268,132,1394,283),float4(1285,122,1398,264),float4(1303,112,1401,239),float4(1321,105,1404,214)};

/// A butterfly from above: both wings turn about the body. `z` its size, `head` where it looks, `beat` from -1 (wings down) to 1 (folded over the back).
float4 wings(V d,float z,float head,float beat){
 [branch]if(dot(d,d)>z*z*52000)return 0;
 V q=turn(d,-head)/z;q=turn(q,-.17);                         // the painted body leans a little
 float lift=beat>0?beat*1.22:beat*.62,k=cos(lift),h=sin(lift);
 float r=abs(q.x),body=smoothstep(12,7,r);r=lerp(r/k,r,body);
 V o=V((q.x<0?-1.:1.)*r,q.y+(1-body)*r*h*.62);               // lifted wings come nearer to the eye
 o=turn(o,.17)+V(191,150);
 float level=z>.52?1.:z>.22?.5:.25;
 float4 f=part(o*level,V(z>.52?0:z>.22?364:550,936),z>.52?V(358,250):z>.22?V(179,125):V(90,62),DOWN);
 f.rgb*=1+(1-body)*(.42*pow(saturate(1-abs(lift-.25)*1.6),2)-.38*saturate(beat));   // the blue flashes when they lie flat
 return f;
}
/// Wing beats: a few quick ones, then it glides with open wings.
float flap(float f){float g=smoothstep(-.25,.45,sin(T*.9+f*2.3));return lerp(.12+.08*sin(T*2+f),.38+.62*sin(T*17+f*5),g);}
/// The fawn drinks where the brook goes over the stones. A small butterfly sits down on its nose; it holds quite still until the guest has left. 46 seconds.
void fawn(V q,inout C c){
 float t=frac(T/60+.62)*60;V B=V(690,489);
 [branch]if(q.x<540||q.x>900||q.y<330||q.y>650)return;
 float up=smoothstep(13,14.3,t)*smoothstep(33.6,32.2,t),guest=smoothstep(20.9,21.1,t)*smoothstep(28.1,27.9,t);
 // Rings where its mouth touches the water
 {V d=(q-V(612,603))*V(1,3.4);float r=length(d),f=frac(T*.55);[branch]if(r<70)c+=C(1,.93,.66)*.30*(1-up)*(smoothstep(5,0,abs(r-58*f))*(1-f)+smoothstep(4,0,abs(r-58*frac(f+.5)))*(1-frac(f+.5)))*smoothstep(626,618,q.x+.0*q.y);}
 c*=1-.42*glow((q-V(750,603))*V(1,4.2),62);
 C tone=C(.80,.80,.62);
 // Body: breath, and a tail that flicks
 V d=q-B;d.y=116-(116-d.y)*(1-.010*sin(T*1.9)*smoothstep(80,20,d.y));
 {float k=smoothstep(97,103,d.x)*smoothstep(44,34,d.y),w=pow(saturate(sin(T*.61)),14)*sin(T*17)*.55+.10*sin(T*1.3);V e=turn(d-V(99,24),w)+V(99,24);
  float4 f=part(lerp(d,e,k),BODY);f.a*=smoothstep(117,109+4*sin(d.x*1.9),d.y);c=lerp(c,f.rgb*tone,f.a);}
 // Neck and head turn in the shoulder; halfway the one picture passes into the other
 V n=d-V(16,27);float ear=pow(saturate(sin(T*.47+1)),20)*sin(T*21),still=1-.9*guest;
 [branch]if(up<.62){V e=turn(n,-1.05*up+.025*sin(T*1.1))-V(0,1.4*sin(T*2.4)*(1-up));e+=V(99,24);
  float k=smoothstep(48,36,e.y)*smoothstep(12,22,e.x)*smoothstep(62,54,e.x);e.x-=k*3*(ear+.3*sin(T*1.7));
  float4 f=part(e,LOWHEAD);c=lerp(c,f.rgb*tone,f.a*smoothstep(.62,.46,up));}
 [branch]if(up>.38){V e=turn(n,.95*(1-up)+still*.03*sin(T*.8)-.03*guest+.19*smoothstep(28.1,29.4,t)*smoothstep(33,31.4,t));e+=V(25,121);
  {float k=smoothstep(33,26,e.x)*smoothstep(46,38,e.y);V o=V(33,40);e=lerp(e,turn(e-o,.22*ear*still+.05*sin(T*1.3)+.16*guest+(t>21.1?.34*exp(-(t-21.1)*2.2)*sin((t-21.1)*24):0))+o,k);}
  {float k=smoothstep(60,67,e.x)*smoothstep(38,30,e.y);V o=V(60,34);e=lerp(e,turn(e-o,.24*pow(saturate(sin(T*.53+2.6)),20)*sin(T*19)*still-.12*guest)+o,k);}
  float4 f=part(e,UPHEAD);
  float lid=smoothstep(.09,.03,abs(frac(t/3.3)-.5)*3.3);lid=max(lid,smoothstep(.12,.05,abs(t-22)));lid=max(lid,.8*smoothstep(21,21.3,t)*smoothstep(23.6,23.1,t));
  f.rgb=lerp(f.rgb,ink(0x9a6432),lid*max(smoothstep(1.1,.7,length((e-V(38,50))/V(6,5))),smoothstep(1.1,.7,length((e-V(66,46))/V(5,5)))));
  c=lerp(c,f.rgb*tone,f.a*smoothstep(.38,.54,up));}
 // The guest
 {float in_=smoothstep(16.5,21,t),out_=smoothstep(28,33,t);V nose=B+V(16,27)+V(32,-57),at=nose+(1-in_)*V(170,-120)+out_*V(-60,-190)+(1-in_+out_)*V(16*sin(T*2.1),12*sin(T*2.9))*step(abs(in_-.5),.4999+step(.0001,out_));
  [branch]if(t>16.5&&t<33){float b=guest>.5?.74+.24*sin(T*1.6):.35+.65*sin(T*15);float4 f=wings((q-at)*V(1,1.1),.082,guest>.5?.1:out_>0?-.3:-.8,b);c=lerp(c,f.rgb*1.05,f.a*smoothstep(16.5,17,t)*smoothstep(33,32,t));}}
}

/// Something soft gives way when a guest sits on it from `on` to `off`: 1 = its full weight
float give(float t,float on,float off){
 float a=t-on,b=t-off;
 return a<0?0:b<0?1-exp(-3*a)*cos(8*a):exp(-2.2*b)*cos(7*b);
}
/// How far the flowers and the fern are pressed down at the time t of the round of a minute
float dipA(float t){return give(t,8,14.5);}   // the flower at the top right
float dipB(float t){return give(t,18,23);}    // its neighbour
float dipC(float t){return give(t,22,30);}    // the low flower
float dipF(float t){return give(t,30,38);}    // the fern
/// What the trunks hide from those that fly behind them
float trunk(V q){
 float y=q.y,mid=lerp(848,772,saturate((y-90)/280)),half=36+40*smoothstep(280,375,y);
 float a=saturate((half-abs(q.x-mid))*.35)*step(y,380);
 float edge=y<250?1545-.45*y:1432-1.05*(y-250);
 return max(a,saturate((q.x-edge)*.25)*step(y,420));
}
/// One of the small butterflies: its own way, wing beats, glides and rests. `far` draws those that are behind the ferns.
void guest(int i,V q,inout C c,float fern){
 float t=frac(T/60)*60;float4 room=BOX[i*60+min((int)t,59)];
 [branch]if(q.x<room.x||q.y<room.y||q.x>room.z||q.y>room.w)return;
 int a=FIRST[i],n=FIRST[i+1];
 [branch]if(t<KEY[a].x||t>=KEY[n-1].x)return;
 int k=a;[loop]for(int j=a+1;j<n-1;j++){if(KEY[j].x<=t)k=j;}
 float4 P=KEY[k],Q=KEY[k+1],O=KEY[max(k-1,a)],R=KEY[min(k+2,n-1)];
 float span=Q.x-P.x,s=(t-P.x)/span;
 bool sits=all(P.yz==Q.yz),fromRest=k>a&&all(P.yz==O.yz),toRest=k+2<n&&all(Q.yz==R.yz);
 V m0=(sits||fromRest)?0:(Q.yz-O.yz)/(Q.x-O.x)*span,m1=(sits||toRest)?0:(R.yz-P.yz)/(R.x-P.x)*span;
 float s2=s*s,s3=s2*s;
 V at=(2*s3-3*s2+1)*P.yz+(s3-2*s2+s)*m0+(-2*s3+3*s2)*Q.yz+(s3-s2)*m1;
 V go=(6*s2-6*s)*(P.yz-Q.yz)+(3*s2-4*s+1)*m0+(3*s2-2*s)*m1;
 float z=lerp(P.w,Q.w,s);
 // 0 sitting, 1 in the air
 float air=sits?0:1;
 if(fromRest)air*=smoothstep(0,.55,t-P.x);
 if(toRest)air*=smoothstep(0,.7,Q.x-t);
 float f=i*2.39996;
 // The two that dance turn round each other
 if(i==4||i==5){
  float e=smoothstep(8,10,t)*smoothstep(24.5,22.5,t),w=t*2.6+(i==5?3.14159:0);
  V o=V(58*cos(w),30*sin(w*1.0)+12*sin(w*2.3));at+=o*e;go=lerp(go,V(-58*sin(w),30*cos(w))*2.6,e);z+=e*.022*sin(w);
 }
 // No straight lines: it tumbles about its way
 at+=air*(10+44*z)*V(sin(T*3.1+f*5)+.6*sin(T*5.3+f),.8*sin(T*4.1+f*3)+.5*sin(T*6.7+f*2))*.75;
 float glide=smoothstep(.25,-.45,sin(T*1.15+f*2));
 float beat=lerp(.36+.64*sin(T*(15.5+i*.45)+f*5),.12+.10*sin(T*2.2+f),glide);
 float open=.40+.52*sin(T*1.25+f+.9*sin(T*.37+f));
 if(i==2)open=.45+.45*sin(T*.9+1.0);
 beat=lerp(open,beat,air);
 at.y-=air*30*z*beat;
 // What it sits on gives way under it
 at.y+=(1-air)*((i==0?11*dipA(t)+11*dipB(t):i==1?12*dipC(t):i==4?14*dipF(t):0));
 float head=lerp(.55*sin(f*3.7),clamp(atan2(go.x,-go.y+.01),-1.3,1.3)*.85,air)+.20*air*sin(T*2.3+f);
 // A shadow on what it sits on
 c*=1-.34*(1-air)*glow((q-at-V(3,26*z+4))*V(1,2.6),105*z);
 // Its image in the water (the first round) and itself (the second)
 float line_=i==2?826:858,near_=(i==2||i==3)?smoothstep(95,20,line_-at.y)*step(at.y,line_)*smoothstep(line_-6,line_+4,q.y):0;
 [loop]for(int m=near_>0?0:1;m<2;m++){
  V e=m==0?V(q.x+2.5*sin(q.y*.45-T*3),2*line_-q.y):q;
  float4 w=wings((e-at)*V(1,m==0?1.25:1.18),z,head,beat);
  [branch]if(w.a>0){
   float haze=smoothstep(.25,.09,z),sun=smoothstep(600,1300,at.x)*smoothstep(520,200,at.y);
   C col=w.rgb*lerp(.72,1,smoothstep(.10,.38,z));
   col=lerp(col,lerp(C(.20,.36,.30),C(.93,.78,.42),sun),.38*haze);
   float a_=w.a*smoothstep(.028,.065,z);
   // the far ones pass behind the trunks and the ferns
   if(z<.17)a_*=1-trunk(q);
   if(z<.22)a_*=1-fern;
   if(m==0){col*=C(.55,.62,.6);a_*=.55*near_;}
   c=lerp(c,col,a_);
  }
 }
}
/// Rings on the water where something touched it at the time `from`
void rings(V q,V at,float from,float t,float strength,inout C c){
 float age=t-from;
 [branch]if(age<0||age>3.2||abs(q.x-at.x)>110||abs(q.y-at.y)>40)return;
 float r=length((q-at)*V(1,3.2));
 float a=smoothstep(4.5,0,abs(r-34*age))+.7*smoothstep(4,0,abs(r-34*max(0,age-.55)))*step(.55,age);
 c+=C(1,.93,.68)*strength*a*(1-age/3.2)*smoothstep(0,.15,age);
}
V move(V u){
 V a=u*0;
 // The brook
 float brook=max(zone(u,V(.310,.730),V(.110,.060)),zone(u,V(.200,.945),V(.200,.075)))*(1-zone(u,V(.440,.930),V(.095,.110)));
 [branch]if(brook>0)a+=ripple(u,.55,.0022)*brook;
 [branch]if(u.x<.41&&u.y>.62&&u.y<.85)a.y-=.0050*(zone(u,V(.307,.668),V(.034,.034))+zone(u,V(.335,.795),V(.065,.040)))*(N(V(u.x*190,u.y*26-T*3.2))-.2);
 return a;
}
C life(V u,V p,C c){
 V q0=u*V(1664,936);
 // Every frond, leaf and blossom has its own hold; a breath of wind goes from the light into the wood
 float blow=pow(saturate(sin(T*.31+u.x*2)),5)+.6*pow(saturate(sin(T*.47+2+u.x*2)),7);
 [branch]if(q0.y<240)LEAVESG(LEAF,q0,.20,.35+1.1*blow,0)
 fawn(q0,c);
 float now=frac(T/60)*60,fern=0;
 [branch]if(q0.x<790&&q0.y>270){int e=cell(q0);[loop]for(int n_=FROND_GO[e];n_<FROND_GO[e+1];n_++){int i=FROND_IN[n_];
  float4 at=FROND_AT[i],on=FROND_ON[i];V m=q0-on.xy;
  [branch]if(m.x>-16&&m.x<at.z+16&&m.y>-16&&m.y<at.w+16){
   V d=q0-on.zw;float l=saturate(length(d)/300),n=i*1.7;
   d=turn(d,l*(.070*wind(n,T*.9-l)+.026*sin(T*1.9+n-2*l)-.10*blow+.03*blow*sin(T*4.2+n-3*l))-(i==14?.085*dipF(now)*saturate(l*1.6):0));
   float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb*(1+.07*sin(T*.9+n)),f.a);fern=max(fern,f.a);
  }
 }}
 [branch]if(q0.x>900&&q0.y>520)[loop]for(int i=0;i<BLADES;i++){
  float4 at=BLADE_AT[i],on=BLADE_ON[i];V m=q0-on.xy;
  [branch]if(m.x>-12&&m.x<at.z+12&&m.y>-12&&m.y<at.w+12){
   V d=q0-on.zw;float l=saturate(length(d)/190),n=i*2.3;
   d=turn(d,.050*wind(n,T*.8-l)+l*.030*sin(T*1.7+n-2*l)+.05*blow*sin(T*3.6+n));
   float4 f=part(d+on.zw-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb,f.a);
  }
 }
 [branch]if(q0.y>380){int e=cell(q0);[loop]for(int n_=BLOOM_GO[e];n_<BLOOM_GO[e+1];n_++){int i_=BLOOM_IN[n_];
  float4 at_=BLOOM_AT[i_],on_=BLOOM_ON[i_];
  V sh=V(0,i_==1?11*dipA(now):i_==3?11*dipB(now):i_==9?12*dipC(now):0),m_=q0-on_.xy-sh;
  [branch]if(m_.x>-14&&m_.y>-14&&m_.x<at_.z+14&&m_.y<at_.w+14){float4 f_=leafy(q0-on_.zw-sh,i_,.13,.4+.9*blow,at_,on_.zw-on_.xy,DOWN);c=lerp(c,f_.rgb,f_.a);}
 }}
 // Seven with lives of their own
 static const float4 RING[6]={float4(545,854,50.45,.50),float4(416,832,36.3,.30),float4(416,832,40.2,.24),float4(416,832,44.1,.24),float4(416,832,47,.30),float4(416,832,55,0)};
 [branch]if(q0.y>790&&q0.y<890&&q0.x>340&&q0.x<740)[loop]for(int o=0;o<5;o++)rings(q0,RING[o].xy,RING[o].z,now,RING[o].w,c);
 [loop]for(int g2=0;g2<7;g2++)guest(g2,q0,c,false);
 // The great flower gives way when its guest sets off, and when it comes back
 float round_=frac((T-46)/60)*60,nod=.016*wind(3.3,T*.7)+.020*blow*sin(T*2.6)+.055*exp(-round_*1.3)*sin(round_*6)+.075*(round_>13?exp(-(round_-13)*1.1)*sin((round_-13)*5.5):0);V foot=V(1440,806);
 [branch]if(q0.x>1240&&q0.x<1620&&q0.y>620&&q0.y<860){float4 at=BIG_AT[0],on=BIG_ON[0];float4 f=part(turn(q0-foot,nod)+foot-on.xy,at.xy,at.zw,DOWN);c=lerp(c,f.rgb,f.a);}
 // The great one rests on its flower; now and then it flies a round and comes back
 {
  float t=round_,air=smoothstep(0,1.2,t)*smoothstep(14,12.4,t),w=saturate(t/14);
  float s=w*w*(3-2*w)*TAU;V rest=foot+turn(V(1409,665)-foot,-nod);V at=lerp(rest,V(1409,665),air)+air*V(-430*sin(s)+60*sin(s*2),-190*(1-cos(s))+34*sin(T*2.3));
  float open=.42+.50*sin(T*1.15+.9*sin(T*.31)),b=lerp(open,.35+.65*sin(T*13),air);
  V d=q0-at-V(0,-14*b*air);float lean=air*clamp(-1.1*cos(s),-.9,.9);
  // Its shadow stays on the petals
  [branch]if(abs(q0.x-1409)<260&&q0.y>440&&air<1){c*=1-.30*(1-air)*glow((q0-rest-V(10,30))*V(1,2.2),75+75*open);}
  float4 f=wings(d,1+.10*air,lean,b);c=lerp(c,f.rgb,f.a);
 }
 // Sun through the leaves
 float shaft=0;[branch]if(u.x>.28)shaft=beams(p,V(.80,-.16),3)*smoothstep(1.0,.2,u.y);
 c+=C(1,.86,.42)*.34*shaft*smoothstep(.28,.60,u.x);
 [branch]if(u.x>.4)c*=1+.10*(N(V(p.x*3+T*.10,p.y*4-T*.07))-.5)*smoothstep(.4,.7,u.x);
 // White water, and sparkles on it
 float falls=zone(u,V(.307,.668),V(.034,.036))+zone(u,V(.335,.795),V(.068,.040));
 [branch]if(falls>0)c+=C(1,.96,.80)*.40*falls*smoothstep(.30,.60,light(c))*(N(V(u.x*260,u.y*20-T*3.0))+.5*N(V(u.x*520,u.y*40-T*4.4))-.5);
 float brook=max(zone(u,V(.310,.730),V(.105,.060)),zone(u,V(.200,.945),V(.190,.075)));
 [branch]if(brook>0)c+=C(1,.90,.58)*.40*glints(u,.55)*brook*smoothstep(.10,.28,light(c));
 // Wings catch the sun as they open
 float blue=smoothstep(.25,.50,c.b-c.r);
 [branch]if(blue>0)c+=C(.22,.55,1)*.10*blue*pow(.5+.5*cos(T*.95+.8*sin(T*.31)+p.x*7+p.y*4),3);
 [branch]if(u.x>.3&&u.y<.9)c+=C(1,.90,.52)*.75*sparks(p+4,7)*smoothstep(.3,.5,u.x)*smoothstep(.9,.8,u.y);
 return c;
}
