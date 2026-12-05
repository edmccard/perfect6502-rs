/// reset
pub const RES: u16 = 159;
/// read not write
pub const RW: u16 = 1156;
/// databus
pub const DB0: u16 = 1005;
pub const DB1: u16 = 82;
pub const DB2: u16 = 945;
pub const DB3: u16 = 650;
pub const DB4: u16 = 1393;
pub const DB5: u16 = 175;
pub const DB6: u16 = 1591;
pub const DB7: u16 = 1349;
/// address bus
pub const AB0: u16 = 268;
pub const AB1: u16 = 451;
pub const AB2: u16 = 1340;
pub const AB3: u16 = 211;
pub const AB4: u16 = 435;
pub const AB5: u16 = 736;
pub const AB6: u16 = 887;
pub const AB7: u16 = 1493;
pub const AB8: u16 = 230;
pub const AB9: u16 = 148;
pub const AB10: u16 = 1443;
pub const AB11: u16 = 399;
pub const AB12: u16 = 1237;
pub const AB13: u16 = 349;
pub const AB14: u16 = 672;
pub const AB15: u16 = 195;
pub const SYNC: u16 = 539;
/// set overflow
pub const SO: u16 = 1672;
pub const CLK0: u16 = 1171;
pub const CLK1OUT: u16 = 1163;
pub const CLK2OUT: u16 = 421;
/// ready
pub const RDY: u16 = 89;
/// non maskable interrupt
pub const NMI: u16 = 1297;
pub const IRQ: u16 = 103;
pub const VCC: u16 = 657;
pub const VSS: u16 = 558;
/// accumulator
pub const A0: u16 = 737;
pub const A1: u16 = 1234;
pub const A2: u16 = 978;
pub const A3: u16 = 162;
pub const A4: u16 = 727;
pub const A5: u16 = 858;
pub const A6: u16 = 1136;
pub const A7: u16 = 1653;
/// y index register
pub const Y0: u16 = 64;
pub const Y1: u16 = 1148;
pub const Y2: u16 = 573;
pub const Y3: u16 = 305;
pub const Y4: u16 = 989;
pub const Y5: u16 = 615;
pub const Y6: u16 = 115;
pub const Y7: u16 = 843;
/// x index register
pub const X0: u16 = 1216;
pub const X1: u16 = 98;
pub const X2: u16 = 1;
pub const X3: u16 = 1648;
pub const X4: u16 = 85;
pub const X5: u16 = 589;
pub const X6: u16 = 448;
pub const X7: u16 = 777;
/// program counter low (first storage node output)
pub const PCL0: u16 = 1139;
pub const PCL1: u16 = 1022;
pub const PCL2: u16 = 655;
pub const PCL3: u16 = 1359;
pub const PCL4: u16 = 900;
pub const PCL5: u16 = 622;
pub const PCL6: u16 = 377;
pub const PCL7: u16 = 1611;
/// program counter low (pre-incremented?, second storage node)
pub const PCLP0: u16 = 488;
pub const PCLP1: u16 = 976;
pub const PCLP2: u16 = 481;
pub const PCLP3: u16 = 723;
pub const PCLP4: u16 = 208;
pub const PCLP5: u16 = 72;
pub const PCLP6: u16 = 1458;
pub const PCLP7: u16 = 1647;
/// program counter low (pre-incremented?, inverse second storage node)
pub const NOT_PCLP0: u16 = 1227;
pub const NOT_PCLP1: u16 = 1102;
pub const NOT_PCLP2: u16 = 1079;
pub const NOT_PCLP3: u16 = 868;
pub const NOT_PCLP4: u16 = 39;
pub const NOT_PCLP5: u16 = 1326;
pub const NOT_PCLP6: u16 = 731;
pub const NOT_PCLP7: u16 = 536;
/// program counter high (first storage node)
pub const PCH0: u16 = 1670;
pub const PCH1: u16 = 292;
pub const PCH2: u16 = 502;
pub const PCH3: u16 = 584;
pub const PCH4: u16 = 948;
pub const PCH5: u16 = 49;
pub const PCH6: u16 = 1551;
pub const PCH7: u16 = 205;
/// program counter high (pre-incremented?, second storage node output)
pub const PCHP0: u16 = 1722;
pub const PCHP1: u16 = 209;
pub const PCHP2: u16 = 1496;
pub const PCHP3: u16 = 141;
pub const PCHP4: u16 = 27;
pub const PCHP5: u16 = 1301;
pub const PCHP6: u16 = 652;
pub const PCHP7: u16 = 1206;
/// program counter high (pre-incremented?, inverse second storage node)
pub const NOT_PCHP0: u16 = 780;
pub const NOT_PCHP1: u16 = 113;
pub const NOT_PCHP2: u16 = 114;
pub const NOT_PCHP3: u16 = 124;
pub const NOT_PCHP4: u16 = 820;
pub const NOT_PCHP5: u16 = 33;
pub const NOT_PCHP6: u16 = 751;
pub const NOT_PCHP7: u16 = 535;
/// C bit of status register (storage node)
pub const P0: u16 = 32;
/// Z bit of status register (storage node)
pub const P1: u16 = 627;
/// I bit of status register (storage node)
pub const P2: u16 = 1553;
/// D bit of status register (storage node)
pub const P3: u16 = 348;
/// there is no bit4 in the status register! (not a storage node)
/// there is no bit4 in the status register!
pub const P4: u16 = 1119;
/// V bit of status register (storage node)
pub const P6: u16 = 1625;
/// N bit of status register (storage node)
pub const P7: u16 = 69;
pub const POUT0: u16 = 687;
pub const POUT1: u16 = 1444;
pub const POUT2: u16 = 1421;
pub const POUT3: u16 = 439;
/// there is no bit4 in the status register! (not a storage node)
/// there is no bit4 in the status register!
pub const POUT4: u16 = 1119;
pub const POUT6: u16 = 77;
pub const POUT7: u16 = 1370;
/// stack pointer
pub const S0: u16 = 1403;
pub const S1: u16 = 183;
pub const S2: u16 = 81;
pub const S3: u16 = 1532;
pub const S4: u16 = 1702;
pub const S5: u16 = 1098;
pub const S6: u16 = 1212;
pub const S7: u16 = 1435;
/// instruction register
pub const IR0: u16 = 328;
pub const IR1: u16 = 1626;
pub const IR2: u16 = 1384;
pub const IR3: u16 = 1576;
pub const IR4: u16 = 1112;
/// ir5 distinguishes branch set from branch clear
pub const IR5: u16 = 1329;
pub const IR6: u16 = 337;
pub const IR7: u16 = 1328;
/// instruction register inverted outputs
pub const NOT_IR0: u16 = 194;
pub const NOT_IR1: u16 = 702;
pub const NOT_IR2: u16 = 1182;
pub const NOT_IR3: u16 = 1125;
pub const NOT_IR4: u16 = 26;
pub const NOT_IR5: u16 = 1394;
pub const NOT_IR6: u16 = 895;
pub const NOT_IR7: u16 = 1320;
/// PLA input - ir0 OR ir1
pub const IRLINE3: u16 = 996;
/// timing control
pub const CLOCK1: u16 = 1536;
/// timing control
pub const CLOCK2: u16 = 156;
/// timing control
pub const T2: u16 = 971;
pub const T3: u16 = 1567;
pub const T4: u16 = 690;
pub const T5: u16 = 909;
/// not Y register
pub const NOT_Y0: u16 = 1025;
pub const NOT_Y1: u16 = 1138;
pub const NOT_Y2: u16 = 1484;
pub const NOT_Y3: u16 = 184;
pub const NOT_Y4: u16 = 565;
pub const NOT_Y5: u16 = 981;
pub const NOT_Y6: u16 = 1439;
pub const NOT_Y7: u16 = 1640;
/// not X register
pub const NOT_X0: u16 = 987;
pub const NOT_X1: u16 = 1434;
pub const NOT_X2: u16 = 890;
pub const NOT_X3: u16 = 1521;
pub const NOT_X4: u16 = 485;
pub const NOT_X5: u16 = 1017;
pub const NOT_X6: u16 = 730;
pub const NOT_X7: u16 = 1561;
/// not stack pointer
pub const NOT_S0: u16 = 418;
pub const NOT_S1: u16 = 1064;
pub const NOT_S2: u16 = 752;
pub const NOT_S3: u16 = 828;
pub const NOT_S4: u16 = 1603;
pub const NOT_S5: u16 = 601;
pub const NOT_S6: u16 = 1029;
pub const NOT_S7: u16 = 181;
/// internal data latch (first storage node)
pub const NOT_IDL0: u16 = 116;
pub const NOT_IDL1: u16 = 576;
pub const NOT_IDL2: u16 = 1485;
pub const NOT_IDL3: u16 = 1284;
pub const NOT_IDL4: u16 = 1516;
pub const NOT_IDL5: u16 = 498;
pub const NOT_IDL6: u16 = 1537;
pub const NOT_IDL7: u16 = 529;
/// internal data latch (driven output)
pub const IDL0: u16 = 1597;
pub const IDL1: u16 = 870;
pub const IDL2: u16 = 1066;
pub const IDL3: u16 = 464;
pub const IDL4: u16 = 1306;
pub const IDL5: u16 = 240;
pub const IDL6: u16 = 1116;
pub const IDL7: u16 = 391;
/// special bus
pub const SB0: u16 = 54;
pub const SB1: u16 = 1150;
pub const SB2: u16 = 1287;
pub const SB3: u16 = 1188;
pub const SB4: u16 = 1405;
pub const SB5: u16 = 166;
pub const SB6: u16 = 1336;
pub const SB7: u16 = 1001;
/// alu output storage node (inverse)
pub const NOT_ALU0: u16 = 394;
pub const NOT_ALU1: u16 = 697;
pub const NOT_ALU2: u16 = 276;
pub const NOT_ALU3: u16 = 495;
pub const NOT_ALU4: u16 = 1490;
pub const NOT_ALU5: u16 = 893;
pub const NOT_ALU6: u16 = 68;
pub const NOT_ALU7: u16 = 1123;
/// ALU output
pub const ALU0: u16 = 401;
pub const ALU1: u16 = 872;
pub const ALU2: u16 = 1637;
pub const ALU3: u16 = 1414;
pub const ALU4: u16 = 606;
pub const ALU5: u16 = 314;
pub const ALU6: u16 = 331;
pub const ALU7: u16 = 765;
/// special bus
/// same node as sb0
pub const DASB0: u16 = 54;
pub const DASB1: u16 = 1009;
pub const DASB2: u16 = 450;
pub const DASB3: u16 = 1475;
/// same node as sb4
pub const DASB4: u16 = 1405;
pub const DASB5: u16 = 263;
pub const DASB6: u16 = 679;
pub const DASB7: u16 = 1494;
/// address low
pub const ADL0: u16 = 413;
pub const ADL1: u16 = 1282;
pub const ADL2: u16 = 1242;
pub const ADL3: u16 = 684;
pub const ADL4: u16 = 1437;
pub const ADL5: u16 = 1630;
pub const ADL6: u16 = 121;
pub const ADL7: u16 = 1299;
/// address high
pub const ADH0: u16 = 407;
pub const ADH1: u16 = 52;
pub const ADH2: u16 = 1651;
pub const ADH3: u16 = 315;
pub const ADH4: u16 = 1160;
pub const ADH5: u16 = 483;
pub const ADH6: u16 = 13;
pub const ADH7: u16 = 1539;
/// data bus
pub const IDB0: u16 = 1108;
pub const IDB1: u16 = 991;
pub const IDB2: u16 = 1473;
pub const IDB3: u16 = 1302;
pub const IDB4: u16 = 892;
pub const IDB5: u16 = 1503;
pub const IDB6: u16 = 833;
pub const IDB7: u16 = 493;
/// data output register (storage node)
pub const NOT_DOR0: u16 = 222;
pub const NOT_DOR1: u16 = 527;
pub const NOT_DOR2: u16 = 1288;
pub const NOT_DOR3: u16 = 823;
pub const NOT_DOR4: u16 = 873;
pub const NOT_DOR5: u16 = 1266;
pub const NOT_DOR6: u16 = 1418;
pub const NOT_DOR7: u16 = 158;
/// data output register
pub const DOR0: u16 = 97;
pub const DOR1: u16 = 746;
pub const DOR2: u16 = 1634;
pub const DOR3: u16 = 444;
pub const DOR4: u16 = 1088;
pub const DOR5: u16 = 1453;
pub const DOR6: u16 = 1415;
pub const DOR7: u16 = 63;
/// predecode register output (anded with not ClearIR)
pub const PD0_CLEARIR: u16 = 1622;
pub const PD1_CLEARIR: u16 = 809;
pub const PD2_CLEARIR: u16 = 1671;
pub const PD3_CLEARIR: u16 = 1587;
pub const PD4_CLEARIR: u16 = 540;
pub const PD5_CLEARIR: u16 = 667;
pub const PD6_CLEARIR: u16 = 1460;
pub const PD7_CLEARIR: u16 = 1410;
/// predecode register (storage node)
pub const PD0: u16 = 758;
pub const PD1: u16 = 361;
pub const PD2: u16 = 955;
pub const PD3: u16 = 894;
pub const PD4: u16 = 369;
pub const PD5: u16 = 829;
pub const PD6: u16 = 1669;
pub const PD7: u16 = 1690;
pub const PD_XXXX10X0: u16 = 1019;
pub const PD_1XX000X0: u16 = 1294;
pub const PD_0XX0XX0X: u16 = 365;
pub const PD_XXX010X1: u16 = 302;
pub const PD_N_0XX0XX0X: u16 = 125;
pub const NOT_TWOCYCLE: u16 = 851;
pub const NOT_TWOCYCLE_PHI1: u16 = 792;
pub const ONEBYTE: u16 = 778;
/// address bus low latched data out (inverse of inverted storage node)
pub const ABL0: u16 = 1096;
pub const ABL1: u16 = 376;
pub const ABL2: u16 = 1502;
pub const ABL3: u16 = 1250;
pub const ABL4: u16 = 1232;
pub const ABL5: u16 = 234;
pub const ABL6: u16 = 178;
pub const ABL7: u16 = 567;
/// address bus low latched data out (storage node, inverted)
pub const NOT_ABL0: u16 = 153;
pub const NOT_ABL1: u16 = 107;
pub const NOT_ABL2: u16 = 707;
pub const NOT_ABL3: u16 = 825;
pub const NOT_ABL4: u16 = 364;
pub const NOT_ABL5: u16 = 1513;
pub const NOT_ABL6: u16 = 1307;
pub const NOT_ABL7: u16 = 28;
/// address bus high latched data out (inverse of inverted storage node)
pub const ABH0: u16 = 1429;
pub const ABH1: u16 = 713;
pub const ABH2: u16 = 287;
pub const ABH3: u16 = 422;
pub const ABH4: u16 = 1143;
pub const ABH5: u16 = 775;
pub const ABH6: u16 = 997;
pub const ABH7: u16 = 489;
/// address bus high latched data out (storage node, inverted)
pub const NOT_ABH0: u16 = 1062;
pub const NOT_ABH1: u16 = 907;
pub const NOT_ABH2: u16 = 768;
pub const NOT_ABH3: u16 = 92;
pub const NOT_ABH4: u16 = 668;
pub const NOT_ABH5: u16 = 1128;
pub const NOT_ABH6: u16 = 289;
pub const NOT_ABH7: u16 = 429;
/// distinguish forward from backward branches
pub const BRANCH_BACK: u16 = 626;
/// distinguish forward from backward branches
pub const BRANCH_FORWARD_PHI1: u16 = 1110;
/// distinguish forward from backward branches in IPC logic
pub const BRANCH_BACK_PHI1: u16 = 771;
/// global pipeline control
pub const NOT_RDY0: u16 = 248;
/// delayed pipeline control
pub const NOT_RDY0_PHI1: u16 = 1272;
/// global pipeline control latched by phi1 and then phi2
pub const NOT_RDY0_DELAY: u16 = 770;
/// global pipeline control latched by phi1 and then phi2 (storage node)
pub const RDY0_DELAY: u16 = 559;
/// retimed reset from pin
pub const RESET0: u16 = 67;
/// retimed and pipelined reset in progress
pub const C1X5RESET: u16 = 926;
/// to pad, yet to be inverted and retimed
pub const NOT_RNWPREPAD: u16 = 187;
/// control datapad output drivers
pub const RNWSTRETCHED: u16 = 353;
/// formerly from DBE pad (6501)
pub const NOT_DBE: u16 = 1035;
/// clock phase 1
pub const CP1: u16 = 710;
/// internal non-overlapping phi2
pub const CCLK: u16 = 943;
/// internal signal
pub const FETCH: u16 = 879;
/// internal signal
pub const CLEARIR: u16 = 1077;
/// drive status byte onto databus
pub const H1X1: u16 = 1042;
/// pla0
pub const OP_STY_CPY_MEM: u16 = 1601;
/// pla1
pub const OP_T3_IND_Y: u16 = 60;
/// pla2
pub const OP_T2_ABS_Y: u16 = 1512;
/// pla3
pub const OP_T0_INY_DEY: u16 = 382;
/// pla4
pub const X_OP_T0_TYA: u16 = 1173;
/// pla5
pub const OP_T0_CPY_INY: u16 = 1233;
/// pla6
pub const OP_T2_IDX_X_XY: u16 = 258;
/// pla7
pub const OP_XY: u16 = 1562;
/// pla8
pub const OP_T2_IND_X: u16 = 84;
/// pla9
pub const X_OP_T0_TXA: u16 = 1543;
/// pla10
pub const OP_T0_DEX: u16 = 76;
/// pla11
pub const OP_T0_CPX_INX: u16 = 1658;
/// pla12
pub const OP_FROM_X: u16 = 1540;
/// pla13
pub const OP_T0_TXS: u16 = 245;
/// pla14
pub const OP_T0_LDX_TAX_TSX: u16 = 985;
/// pla15
pub const OP_TPLUS_DEX: u16 = 786;
/// pla16
pub const OP_TPLUS_INX: u16 = 1664;
/// pla17
pub const OP_T0_TSX: u16 = 682;
/// pla18
pub const OP_TPLUS_INY_DEY: u16 = 1482;
/// pla19
pub const OP_T0_LDY_MEM: u16 = 665;
/// pla20
pub const OP_T0_TAY_LDY_NOT_IDX: u16 = 286;
/// pla21
pub const OP_T0_JSR: u16 = 271;
/// pla22
pub const OP_T5_BRK: u16 = 370;
/// pla23
pub const OP_T0_PHP_PHA: u16 = 552;
/// pla24
pub const OP_T4_RTS: u16 = 1612;
/// pla25
pub const OP_T3_PLP_PLA: u16 = 1487;
/// pla26
pub const OP_T5_RTI: u16 = 784;
/// pla27
pub const OP_ROR: u16 = 244;
/// pla28
pub const OP_T2: u16 = 788;
/// pla29
pub const OP_T0_EOR: u16 = 1623;
/// pla30
pub const OP_JMP: u16 = 764;
/// pla31
pub const OP_T2_ABS: u16 = 1057;
/// pla32
pub const OP_T0_ORA: u16 = 403;
/// pla33
pub const OP_T2_ADL_ADD: u16 = 204;
/// pla34
pub const OP_T0: u16 = 1273;
/// pla35
pub const OP_T2_STACK: u16 = 1582;
/// pla36
pub const OP_T3_STACK_BIT_JMP: u16 = 1031;
/// pla37
pub const OP_T4_BRK_JSR: u16 = 804;
/// pla38
pub const OP_T4_RTI: u16 = 1311;
/// pla39
pub const OP_T3_IND_X: u16 = 1428;
/// pla40
pub const OP_T4_IND_Y: u16 = 492;
/// pla41
pub const OP_T2_IND_Y: u16 = 1204;
/// pla42
pub const OP_T3_ABS_IDX: u16 = 58;
/// pla43
pub const OP_PLP_PLA: u16 = 1520;
/// pla44
pub const OP_INC_NOP: u16 = 324;
/// pla45
pub const OP_T4_IND_X: u16 = 1259;
/// pla46
pub const X_OP_T3_IND_Y: u16 = 342;
/// pla47
pub const OP_RTI_RTS: u16 = 857;
/// pla48
pub const OP_T2_JSR: u16 = 712;
/// pla49
pub const OP_T0_CPX_CPY_INX_INY: u16 = 1337;
/// pla50
pub const OP_T0_CMP: u16 = 1355;
/// pla51   //  52:111XXXXX  1  0  T0SBC
pub const OP_T0_SBC: u16 = 787;
/// pla52   //  51:X11XXXXX  1  0  T0ADCSBC
pub const OP_T0_ADC_SBC: u16 = 575;
/// pla53
pub const OP_ROL_ROR: u16 = 1466;
/// pla54
pub const OP_T3_JMP: u16 = 1381;
/// pla55
pub const OP_SHIFT: u16 = 546;
/// pla56
pub const OP_T5_JSR: u16 = 776;
/// pla57
pub const OP_T2_STACK_ACCESS: u16 = 157;
/// pla58
pub const OP_T0_TYA: u16 = 257;
/// pla59
pub const OP_TPLUS_ORA_AND_EOR_ADC: u16 = 1243;
/// pla60
pub const OP_TPLUS_ADC_SBC: u16 = 822;
/// pla61
pub const OP_TPLUS_SHIFT_A: u16 = 1324;
/// pla62
pub const OP_T0_TXA: u16 = 179;
/// pla63
pub const OP_T0_PLA: u16 = 131;
/// pla64
pub const OP_T0_LDA: u16 = 1420;
/// pla65
pub const OP_T0_ACC: u16 = 1342;
/// pla66
pub const OP_T0_TAY: u16 = 4;
/// pla67
pub const OP_T0_SHIFT_A: u16 = 1396;
/// pla68
pub const OP_T0_TAX: u16 = 167;
/// pla69
pub const OP_T0_BIT: u16 = 303;
/// pla70
pub const OP_T0_AND: u16 = 1504;
/// pla71
pub const OP_T4_ABS_IDX: u16 = 354;
/// pla72
pub const OP_T5_IND_Y: u16 = 1168;
/// pla73 (has extra non-pla input)
pub const OP_BRANCH_DONE: u16 = 1721;
/// pla74
pub const OP_T2_PHA: u16 = 1086;
/// pla75
pub const OP_T0_SHIFT_RIGHT_A: u16 = 1074;
/// pla76
pub const OP_SHIFT_RIGHT: u16 = 1246;
/// pla77
pub const OP_T2_BRK: u16 = 487;
/// pla78
pub const OP_T3_JSR: u16 = 579;
/// pla79
pub const OP_STA_CMP: u16 = 145;
/// pla80 (T2BR, 83 for Balazs)
pub const OP_T2_BRANCH: u16 = 1239;
/// pla81
pub const OP_T2_ZP_ZP_IDX: u16 = 285;
/// pla82
pub const OP_T2_IND: u16 = 1524;
/// pla97)
pub const OP_T2_ABS_ACCESS: u16 = 273;
/// pla84
pub const OP_T5_RTS: u16 = 0;
/// pla85
pub const OP_T4: u16 = 341;
/// pla86
pub const OP_T3: u16 = 120;
/// pla87
pub const OP_T0_BRK_RTI: u16 = 1478;
/// pla88
pub const OP_T0_JMP: u16 = 594;
/// pla89
pub const OP_T5_IND_X: u16 = 1210;
/// pla97)
pub const OP_T3_ABS_IDX_IND: u16 = 677;
/// pla91
pub const X_OP_T4_IND_Y: u16 = 461;
/// pla92
pub const X_OP_T3_ABS_IDX: u16 = 447;
/// pla93
pub const OP_T3_BRANCH: u16 = 660;
/// pla94
pub const OP_BRK_RTI: u16 = 1557;
/// pla95
pub const OP_JSR: u16 = 259;
/// pla96
pub const X_OP_JMP: u16 = 1052;
/// pla97 (feeds into pla83 and pla90  -- no normal pla output)
pub const OP_PUSH_PULL: u16 = 791;
/// pla98
pub const OP_STORE: u16 = 517;
/// pla99
pub const OP_T4_BRK: u16 = 352;
/// pla100
pub const OP_T2_PHP: u16 = 750;
/// pla101
pub const OP_T2_PHP_PHA: u16 = 932;
/// pla102
pub const OP_T4_JMP: u16 = 1589;
/// pla103
pub const OP_T5_RTI_RTS: u16 = 446;
/// pla104
pub const XX_OP_T5_JSR: u16 = 528;
/// pla105
pub const OP_T2_JMP_ABS: u16 = 309;
/// pla106
pub const X_OP_T3_PLP_PLA: u16 = 1430;
/// pla107
pub const OP_LSR_ROR_DEC_INC: u16 = 53;
/// pla108
pub const OP_ASL_ROL: u16 = 691;
/// pla109
pub const OP_T0_CLI_SEI: u16 = 1292;
/// pla110
pub const OP_TPLUS_BIT: u16 = 1646;
/// pla111
pub const OP_T0_CLC_SEC: u16 = 1114;
/// pla112
pub const OP_T3_MEM_ZP_IDX: u16 = 904;
/// pla113
pub const X_OP_TPLUS_ADC_SBC: u16 = 1155;
/// pla114
pub const X_OP_T0_BIT: u16 = 1476;
/// pla115
pub const OP_T0_PLP: u16 = 1226;
/// pla116
pub const X_OP_T4_RTI: u16 = 1569;
/// pla117
pub const OP_TPLUS_CMP: u16 = 301;
/// pla118
pub const OP_TPLUS_CPX_CPY_ABS: u16 = 950;
/// pla119
pub const OP_TPLUS_ASL_ROL_A: u16 = 1665;
/// pla120
pub const OP_TPLUS_CPX_CPY_IMM_ZP: u16 = 1710;
/// pla121 (feeds into pla130 -- no normal pla output)
pub const X_OP_PUSH_PULL: u16 = 1050;
/// pla122
pub const OP_T0_CLD_SED: u16 = 1419;
/// pla123 (IR bit6 used only to detect branch type)
pub const NOT_OP_BRANCH_BIT6: u16 = 840;
/// pla124
pub const OP_T3_MEM_ABS: u16 = 607;
/// pla125
pub const OP_T2_MEM_ZP: u16 = 219;
/// pla126
pub const OP_T5_MEM_IND_IDX: u16 = 1385;
/// pla127
pub const OP_T4_MEM_ABS_IDX: u16 = 281;
/// pla128 (IR bit7 used only to detect branch type)
pub const NOT_OP_BRANCH_BIT7: u16 = 1174;
/// pla129
pub const OP_CLV: u16 = 1164;
/// pla121 and ir0)
pub const OP_IMPLIED: u16 = 1006;
pub const NOT_OP_BRANCH_DONE: u16 = 1048;
pub const NOT_OP_T3_BRANCH: u16 = 1708;
pub const OP_ANDS: u16 = 1228;
pub const OP_EORS: u16 = 1689;
pub const OP_ORS: u16 = 522;
pub const OP_SUMS: u16 = 1196;
pub const OP_SRS: u16 = 934;
pub const NOT_OP_STORE: u16 = 925;
pub const NOT_WR: u16 = 1352;
pub const OP_RMW: u16 = 434;
pub const SHORT_CIRCUIT_IDX_ADD: u16 = 1185;
pub const SHORT_CIRCUIT_BRANCH_ADD: u16 = 430;
pub const NOT_OP_SET_C: u16 = 252;
pub const NNT2BR: u16 = 967;
pub const NOT_BRTAKEN: u16 = 1544;
pub const IRQP: u16 = 675;
pub const NOT_IRQP: u16 = 888;
pub const NMIP: u16 = 1032;
pub const NOT_NMIP: u16 = 297;
pub const NOT_NMIG: u16 = 264;
pub const NMIL: u16 = 1374;
/// retimed reset from pin
pub const RESP: u16 = 67;
/// retimed and pipelined reset in progress
pub const RESG: u16 = 926;
pub const VEC0: u16 = 1465;
pub const VEC1: u16 = 1481;
pub const NOT_VEC: u16 = 1134;
/// interrupt handler related
pub const D1X1: u16 = 827;
/// interrupt handler related
pub const BRK_DONE: u16 = 1382;
/// interrupt handler related
pub const INTG: u16 = 1350;
/// latched #VEC
pub const PIPE_VEC: u16 = 1431;
pub const PIPET_SYNC: u16 = 537;
pub const PIPET2OUT: u16 = 40;
pub const PIPET3OUT: u16 = 706;
pub const PIPET4OUT: u16 = 1373;
pub const PIPET5OUT: u16 = 940;
pub const PIPEIPCRELATED: u16 = 832;
pub const PIPEUNK01: u16 = 1530;
pub const PIPEUNK02: u16 = 974;
pub const PIPEUNK03: u16 = 1436;
pub const PIPEUNK04: u16 = 99;
pub const PIPEUNK05: u16 = 44;
pub const PIPEUNK06: u16 = 443;
pub const PIPEUNK07: u16 = 215;
pub const PIPEUNK08: u16 = 338;
pub const PIPEUNK09: u16 = 199;
pub const PIPEUNK10: u16 = 215;
pub const PIPEUNK11: u16 = 1011;
pub const PIPEUNK12: u16 = 1283;
pub const PIPEUNK13: u16 = 1442;
pub const PIPEUNK14: u16 = 1607;
/// inverse of H1x1, write P onto idb (PHP, interrupt)
pub const PIPEUNK15: u16 = 1577;
pub const PIPEUNK16: u16 = 1051;
pub const PIPEUNK17: u16 = 1078;
pub const PIPEUNK18: u16 = 899;
pub const PIPEUNK19: u16 = 832;
pub const PIPEUNK20: u16 = 294;
pub const PIPEUNK21: u16 = 1176;
/// becomes dpc22
pub const PIPEUNK22: u16 = 561;
pub const PIPEUNK23: u16 = 596;
pub const PIPEPHI2RESET0: u16 = 449;
/// a second copy of the same latch
pub const PIPEPHI2RESET0X: u16 = 1036;
pub const PIPEUNK26: u16 = 1321;
pub const PIPEUNK27: u16 = 73;
pub const PIPEUNK28: u16 = 685;
pub const PIPEUNK29: u16 = 1008;
pub const PIPEUNK30: u16 = 1652;
pub const PIPEUNK31: u16 = 614;
pub const PIPEUNK32: u16 = 960;
pub const PIPEUNK33: u16 = 848;
pub const PIPEUNK34: u16 = 56;
pub const PIPEUNK35: u16 = 1713;
pub const PIPEUNK36: u16 = 729;
pub const PIPEUNK37: u16 = 197;
pub const PIPE_WR_PHI2: u16 = 1131;
pub const PIPEUNK39: u16 = 151;
pub const PIPEUNK40: u16 = 456;
pub const PIPEUNK41: u16 = 1438;
pub const PIPEUNK42: u16 = 1104;
pub const PIPE_T0: u16 = 554;
pub const PIPEVECTORA0: u16 = 357;
pub const PIPEVECTORA1: u16 = 170;
pub const PIPEVECTORA2: u16 = 45;
pub const _0_ADL0: u16 = 217;
pub const _0_ADL1: u16 = 686;
pub const _0_ADL2: u16 = 1193;
pub const PIPEDPC28: u16 = 683;
pub const ALUA0: u16 = 1167;
pub const ALUA1: u16 = 1248;
pub const ALUA2: u16 = 1332;
pub const ALUA3: u16 = 1680;
pub const ALUA4: u16 = 1142;
pub const ALUA5: u16 = 530;
pub const ALUA6: u16 = 1627;
pub const ALUA7: u16 = 1522;
pub const ALUB0: u16 = 977;
pub const ALUB1: u16 = 1432;
pub const ALUB2: u16 = 704;
pub const ALUB3: u16 = 96;
pub const ALUB4: u16 = 1645;
pub const ALUB5: u16 = 1678;
pub const ALUB6: u16 = 235;
pub const ALUB7: u16 = 1535;
pub const C01: u16 = 1285;
pub const C12: u16 = 505;
pub const C23: u16 = 1023;
pub const C34: u16 = 78;
pub const C45: u16 = 142;
pub const C56: u16 = 500;
pub const C67: u16 = 1314;
/// alu raw carry out (no decimal adjust)
pub const C78: u16 = 808;
pub const C78_PHI2: u16 = 560;
/// lower nibble decimal carry
pub const DC34: u16 = 1372;
/// carry for decimal mode
pub const DC78: u16 = 333;
pub const DC78_PHI2: u16 = 164;
pub const NOT_C01: u16 = 1506;
pub const NOT_C12: u16 = 1122;
pub const NOT_C23: u16 = 1003;
pub const NOT_C34: u16 = 1425;
pub const NOT_C45: u16 = 1571;
pub const NOT_C56: u16 = 427;
pub const NOT_C67: u16 = 592;
pub const NOT_C78: u16 = 1327;
pub const DA_C01: u16 = 623;
pub const DA_AB2: u16 = 216;
pub const DA_AXB2: u16 = 516;
pub const DA_C45: u16 = 1144;
pub const NOT_DA_ADD1: u16 = 901;
pub const NOT_DA_ADD2: u16 = 699;
pub const NOT_AXBXC0: u16 = 371;
pub const NOT_AXBXC1: u16 = 965;
pub const NOT_AXBXC2: u16 = 22;
pub const NOT_AXBXC3: u16 = 274;
pub const NOT_AXBXC4: u16 = 651;
pub const NOT_AXBXC5: u16 = 486;
pub const NOT_AXBXC6: u16 = 1197;
pub const NOT_AXBXC7: u16 = 532;
pub const AXB1: u16 = 425;
pub const AXB3: u16 = 640;
pub const AXB5: u16 = 1220;
pub const AXB7: u16 = 1241;
pub const NOT_AXB0: u16 = 1525;
pub const NOT_AXB2: u16 = 701;
pub const NOT_AXB4: u16 = 308;
pub const NOT_AXB6: u16 = 1459;
pub const AXB0_NOT_C0IN: u16 = 555;
pub const AXB2_NOT_C12: u16 = 193;
pub const AXB4_NOT_C34: u16 = 65;
pub const AXB6_NOT_C56: u16 = 174;
pub const NOT_AXB1_C01: u16 = 295;
pub const NOT_AXB3_C23: u16 = 860;
pub const NOT_AXB5_C45: u16 = 817;
pub const NOT_AXB7_C67: u16 = 1217;
pub const NOT_A_B0: u16 = 1628;
pub const NOT_A_B1: u16 = 841;
pub const NOT_A_B2: u16 = 681;
pub const NOT_A_B3: u16 = 350;
pub const NOT_A_B4: u16 = 1063;
pub const NOT_A_B5: u16 = 477;
pub const NOT_A_B6: u16 = 336;
pub const NOT_A_B7: u16 = 1318;
pub const A_B0: u16 = 693;
pub const A_B1: u16 = 1021;
pub const A_B2: u16 = 110;
pub const A_B3: u16 = 1313;
pub const A_B4: u16 = 918;
pub const A_B5: u16 = 1236;
pub const A_B6: u16 = 803;
pub const A_B7: u16 = 117;
pub const NOT_APLUSB0: u16 = 143;
pub const NOT_APLUSB1: u16 = 155;
pub const NOT_APLUSB2: u16 = 1691;
pub const NOT_APLUSB3: u16 = 649;
pub const NOT_APLUSB4: u16 = 404;
pub const NOT_APLUSB5: u16 = 1632;
pub const NOT_APLUSB6: u16 = 1084;
pub const NOT_APLUSB7: u16 = 1398;
pub const NOT_AXB1: u16 = 953;
pub const NOT_AXB3: u16 = 884;
pub const NOT_AXB5: u16 = 1469;
pub const NOT_AXB7: u16 = 177;
/// alu result latch input
pub const NOT_ALURESULT0: u16 = 957;
pub const NOT_ALURESULT1: u16 = 250;
pub const NOT_ALURESULT2: u16 = 740;
pub const NOT_ALURESULT3: u16 = 1071;
pub const NOT_ALURESULT4: u16 = 296;
pub const NOT_ALURESULT5: u16 = 277;
pub const NOT_ALURESULT6: u16 = 722;
pub const NOT_ALURESULT7: u16 = 304;
/// load ABL latches from ADL bus
pub const ADL_ABL: u16 = 639;
/// load ABL latches from ADL bus
pub const DPC_1_ADL_ABL: u16 = 639;
/// load ABH latches from ADH bus
pub const ADH_ABH: u16 = 821;
/// load ABH latches from ADH bus
pub const DPC_2_ADH_ABH: u16 = 821;
/// drive sb from y
pub const DPC0_YSB: u16 = 801;
/// load y from sb
pub const DPC1_SBY: u16 = 325;
/// drive sb from x
pub const DPC2_XSB: u16 = 1263;
/// load x from sb
pub const DPC3_SBX: u16 = 1186;
/// drive sb from stack pointer
pub const DPC4_SSB: u16 = 1700;
/// drive adl from stack pointer
pub const DPC5_SADL: u16 = 1468;
/// load stack pointer from sb
pub const DPC6_SBS: u16 = 874;
/// recirculate stack pointer
pub const DPC7_SS: u16 = 654;
/// select not-idb input
pub const DPC8_NDBADD: u16 = 1068;
/// select idb input
pub const DPC9_DBADD: u16 = 859;
/// select adl input
pub const DPC10_ADLADD: u16 = 437;
/// select sb
pub const DPC11_SBADD: u16 = 549;
/// select zero
pub const DPC12_0ADD: u16 = 984;
/// a or b
pub const DPC13_ORS: u16 = 59;
/// logical right shift
pub const DPC14_SRS: u16 = 362;
/// a and b
pub const DPC15_ANDS: u16 = 574;
/// a xor b (?)
pub const DPC16_EORS: u16 = 1666;
/// a plus b (?)
pub const DPC17_SUMS: u16 = 921;
/// alu carry in
pub const ALUCIN: u16 = 910;
pub const NOT_ALUCIN: u16 = 1165;
/// decimal related (inverted)
pub const DPC18_NOT_DAA: u16 = 1201;
/// alu to sb bit 7 only
pub const DPC19_ADDSB7: u16 = 214;
/// alu to sb bits 6-0 only
pub const DPC20_ADDSB06: u16 = 129;
/// alu to adl
pub const DPC21_ADDADL: u16 = 1015;
/// alu raw carry out (no decimal adjust)
pub const ALURAWCOUT: u16 = 808;
/// alu carry out (inverted)
pub const NOT_ALUCOUT_NODE_412: u16 = 412;
/// alu carry out (latched by phi2)
pub const ALUCOUT: u16 = 1146;
pub const NOT_ALUCOUT_NODE_206: u16 = 206;
pub const NOT_NOT_ALUCOUT: u16 = 465;
/// alu overflow out
pub const NOT_ALUVOUT: u16 = 1308;
/// alu overflow out (latched by phi2)
pub const ALUVOUT: u16 = 938;
/// not (databus is zero)
pub const NOT_DBZ: u16 = 1268;
/// databus is zero
pub const DBZ: u16 = 744;
/// databus is negative (top bit of db)
pub const DBNEG: u16 = 1200;
/// decimal related/SBC only (inverted)
pub const DPC22_NOT_DSA: u16 = 725;
/// (optionalls decimal-adjusted) sb to acc
pub const DPC23_SBAC: u16 = 534;
/// acc to sb
pub const DPC24_ACSB: u16 = 1698;
/// sb pass-connects to idb (bi-directionally)
pub const DPC25_SBDB: u16 = 1060;
/// acc to idb
pub const DPC26_ACDB: u16 = 1331;
/// sb pass-connects to adh (bi-directionally)
pub const DPC27_SBADH: u16 = 140;
/// zero to adh0 bit0 only
pub const DPC28_0ADH0: u16 = 229;
/// zero to adh bits 7-1 only
pub const DPC29_0ADH17: u16 = 203;
/// load pch from adh
pub const DPC30_ADHPCH: u16 = 48;
/// load pch from pch incremented
pub const DPC31_PCHPCH: u16 = 741;
/// drive adh from pch incremented
pub const DPC32_PCHADH: u16 = 1235;
/// drive idb from pch incremented
pub const DPC33_PCHDB: u16 = 247;
/// pch carry in and pcl FF detect?
pub const DPC34_PCLC: u16 = 1704;
/// pch 0x?F detect - half-carry
pub const DPC35_PCHC: u16 = 1334;
/// pcl carry in (inverted)
pub const DPC36_NOT_IPC: u16 = 379;
/// drive idb from pcl incremented
pub const DPC37_PCLDB: u16 = 283;
/// drive adl from pcl incremented
pub const DPC38_PCLADL: u16 = 438;
/// load pcl from pcl incremented
pub const DPC39_PCLPCL: u16 = 898;
/// load pcl from adl
pub const DPC40_ADLPCL: u16 = 414;
/// pass-connect adl to mux node driven by idl
pub const DPC41_DL_ADL: u16 = 1564;
/// pass-connect adh to mux node driven by idl
pub const DPC42_DL_ADH: u16 = 41;
/// pass-connect idb to mux node driven by idl
pub const DPC43_DL_DB: u16 = 863;
