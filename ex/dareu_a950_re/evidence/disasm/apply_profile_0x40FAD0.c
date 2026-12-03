functions found: 27
typedef struct st_40fad0_0 {
    unsigned int field_0;
    unsigned int field_4;
    char padding_8[560];
    unsigned int field_238;
    char padding_23c[1156];
    char field_6c0;
    char padding_6c1[23];
    char field_6d8;
    char padding_6d9[7];
    unsigned int field_6e0;
    char padding_6e4[12];
    char field_6f0;
    char padding_6f1[111];
    char field_760;
    char padding_761[3];
    char field_764;
    char padding_765[3];
    char field_768;
    char padding_769[3];
    char field_76c;
    char padding_76d[3];
    int field_770;
    char field_774;
    char padding_775[3];
    char field_778;
    char padding_779[3];
    char field_77c;
    char padding_77d[3];
    char field_780;
    char padding_781[3];
    unsigned int field_784;
    char padding_788[44];
    char field_7b4;
    char padding_7b5[3];
    unsigned int field_7b8;
    unsigned int field_7bc;
    char field_7c0;
    char field_7c1;
    char field_7c2;
    char padding_7c3[41];
    char field_7ec;
    char padding_7ed[3];
    char field_7f0;
    char padding_7f1[3];
    unsigned int field_7f4;
    char field_7f8;
    char field_7f9;
    char field_7fa;
} st_40fad0_0;

typedef struct st_40fad0_4 {
    char padding_0[20];
    unsigned short field_14;
} st_40fad0_4;

typedef struct st_40fad0_1 {
    char padding_0[8];
    unsigned int field_8;
    char padding_c[124];
    char field_88;
    char padding_89[3];
    char field_8c;
    char padding_8d[3];
    char field_90;
    char padding_91[3];
    char field_94;
    char padding_95[3];
    int field_98;
    char field_9c;
    char padding_9d[3];
    char field_a0;
    char padding_a1[3];
    char field_a4;
    char padding_a5[3];
    char field_a8;
    char padding_a9[3];
    unsigned int field_ac;
    char padding_b0[44];
    char field_dc;
    char padding_dd[3];
    unsigned int field_e0;
    unsigned int field_e4;
    char field_e8;
    char field_e9;
    char field_ea;
    char padding_eb[41];
    char field_114;
    char padding_115[3];
    char field_118;
    char padding_119[3];
    unsigned int field_11c;
    char field_120;
    char field_121;
    char field_122;
} st_40fad0_1;

typedef struct st_40fad0_2 {
    char padding_0[32];
    unsigned int field_20;
} st_40fad0_2;

typedef struct st_40fad0_7 {
    struct st_40fad0_6 *field_0;
    struct st_40fad0_7 *field_4;
} st_40fad0_7;

typedef struct st_40fad0_6 {
    char padding_0[100];
    unsigned int field_64;
} st_40fad0_6;

typedef struct st_40fad0_5 {
    char padding_0[16];
    int field_10;
    char padding_14[1516];
    unsigned int field_600;
    char padding_604[16];
    unsigned int field_614;
    unsigned int field_618;
    unsigned int field_61c;
} st_40fad0_5;

typedef struct st_40fad0_3 {
    unsigned int field_0;
} st_40fad0_3;

extern char g_5a2d7c;
extern char g_5a2dc8;
extern char g_5a2e50;
extern char g_5a2e88;
extern char g_5d4010;
extern char g_5d456f;
extern char g_5d457b;
extern char g_5d4587;
extern char g_5d4593;
extern char g_5d459f;
extern st_40fad0_7 *g_5d5de0;
extern void g_5eedbc;
extern unsigned int g_5eedd4;
extern unsigned int g_5eee44;
extern st_40fad0_3 *g_5fca74;
extern st_40fad0_5 *g_6015a8;
extern unsigned int g_6015ac;

int sub_40fad0(void)
{
    unsigned int v116;  // ebx
    st_40fad0_0 *v117;  // ebp
    char v126;  // bl
    int v127;  // edi
    char v128;  // cl
    int k;  // eax
    int v130;  // edi
    unsigned short *v131;  // eax
    unsigned short *v132;  // eax
    unsigned short *v133;  // eax
    unsigned short *v134;  // eax
    int v135;  // eax
    unsigned int v118;  // ecx
    char v136;  // bl
    int v137;  // edi
    char v138;  // cl
    int l;  // eax
    int i;  // edi
    unsigned int v141;  // ebx
    char v142;  // bl
    int v143;  // ebp, Other Possible Types: unsigned int
    unsigned int v144;  // esi
    char v145;  // 4152
    unsigned int v119;  // esi
    char v146;  // 4168
    unsigned int v147;  // ebx
    unsigned int v148;  // edi
    char v149;  // al
    char v150;  // 4124
    char v151;  // 4123
    char v152;  // 4139
    unsigned int v120;  // eax
    char v153;  // 4145
    char v154;  // 4174
    int v155;  // esi
    int index;  // eax
    unsigned int *v157;  // ecx
    char v158;  // 4117
    unsigned int v159;  // esi
    unsigned int v160;  // ebx
    char v161;  // 4114
    char v162;  // 4116
    unsigned int v121;  // edi
    char v163;  // 4116
    char v164;  // 4116
    char v165;  // 4116
    unsigned int v166;  // edx
    char v167;  // al
    char v168;  // 4116
    st_40fad0_7 *iter;  // eax
    unsigned int v170;  // eax
    unsigned int v171;  // eax
    int v122;  // eax
    unsigned int v172;  // eax
    unsigned int v123;  // ecx
    unsigned int v124;  // edx
    unsigned int idx;  // esi
    int v0;  // [bp-0x2d4]
    unsigned int v1;  // [bp-0x2cc]
    unsigned int v2;  // [bp-0x2cc]
    unsigned int v3;  // [bp-0x2c8]
    unsigned int v4;  // [bp-0x2bc]
    char v5;  // [bp-0x2bc]
    char v6;  // [bp-0x2bb]
    unsigned int v7;  // [bp-0x2b8]
    unsigned int v8;  // [bp-0x2b0]
    char v9;  // [bp-0x2b0]
    char v10;  // [bp-0x2af]
    unsigned int v11;  // [bp-0x2a4]
    char v12;  // [bp-0x2a4]
    char v13;  // [bp-0x2a3]
    unsigned int v14;  // [bp-0x298]
    char v15;  // [bp-0x298]
    char v16;  // [bp-0x297]
    unsigned int v17;  // [bp-0x28c]
    char v18;  // [bp-0x28c]
    char v19;  // [bp-0x28b]
    unsigned int v20;  // [bp-0x284]
    int v21;  // [bp-0x280]
    char v22;  // [bp-0x280]
    char v23;  // [bp-0x27f]
    unsigned int v24;  // [bp-0x278]
    st_40fad0_1 *v25;  // [bp-0x274]
    char v26;  // [bp-0x274]
    char v27;  // [bp-0x273]
    unsigned int v28;  // [bp-0x270]
    unsigned int v29;  // [bp-0x26c]
    unsigned int v30;  // [bp-0x268]
    char *v31;  // [bp-0x264]
    unsigned int v32;  // [bp-0x260]
    unsigned int v33;  // [bp-0x254]
    unsigned int v34;  // [bp-0x250]
    int v35;  // [bp-0x244]
    unsigned int v36;  // [bp-0x240]
    char *v37;  // [bp-0x23c], Other Possible Types: unsigned int
    unsigned int v38;  // [bp-0x238]
    unsigned int v39;  // [bp-0x234]
    LPARAM v40;  // [bp-0x230], Other Possible Types: unsigned int
    unsigned int v41;  // [bp-0x22c]
    unsigned int v42;  // [bp-0x228]
    char v43;  // [bp-0x221]
    int v44;  // [bp-0x21c]
    unsigned int v45;  // [bp-0x214]
    st_40fad0_2 *v46;  // [bp-0x210], Other Possible Types: unsigned int
    unsigned int v47;  // [bp-0x20c]
    st_40fad0_4 *v48;  // [bp-0x208], Other Possible Types: unsigned int
    unsigned int v49;  // [bp-0x200]
    unsigned int v50;  // [bp-0x1fc]
    unsigned int v51;  // [bp-0x1f8]
    unsigned int v52;  // [bp-0x1f4]
    unsigned int v53;  // [bp-0x1f0]
    char v54;  // [bp-0x1ec]
    char v55;  // [bp-0x1e4]
    char v56;  // [bp-0x1e3], Other Possible Types: unsigned int
    char v57;  // [bp-0x1e2]
    char v58;  // [bp-0x1e1]
    char v59;  // [bp-0x1e0]
    char v60;  // [bp-0x1df], Other Possible Types: unsigned int
    char v61;  // [bp-0x1de]
    char v62;  // [bp-0x1dd]
    char v63;  // [bp-0x1dc]
    char v64;  // [bp-0x1db]
    char v65;  // [bp-0x1d8]
    unsigned int v66;  // [bp-0x1d7], Other Possible Types: char
    char v67;  // [bp-0x1d6]
    char v68;  // [bp-0x1d5]
    char v69;  // [bp-0x1d4]
    char v70;  // [bp-0x1d3], Other Possible Types: unsigned int
    char v71;  // [bp-0x1cf]
    char v72;  // [bp-0x1cc]
    char v73;  // [bp-0x1cb]
    char v74;  // [bp-0x1ca]
    char v75;  // [bp-0x1c9]
    char v76;  // [bp-0x1c8]
    char v77;  // [bp-0x1c7]
    char v78;  // [bp-0x1c6]
    char v79;  // [bp-0x1c4]
    char v80;  // [bp-0x1c3], Other Possible Types: unsigned int
    char v81;  // [bp-0x1c2]
    char v82;  // [bp-0x1c1]
    char v83;  // [bp-0x1c0]
    char v84;  // [bp-0x1bf], Other Possible Types: unsigned int
    char v85;  // [bp-0x1be]
    char v86;  // [bp-0x1bb]
    char v87[31];  // [bp-0x1b0]
    char v88;  // [bp-0x191]
    char v89[220];  // [bp-0x190]
    char v90[31];  // [bp-0x190]
    unsigned int v91;  // [bp-0xb4]
    unsigned int v92;  // [bp-0xb0]
    unsigned int v93;  // [bp-0xac]
    unsigned int v94;  // [bp-0xa0]
    char v95;  // [bp-0x9c]
    unsigned int v96;  // [bp-0x90]
    unsigned int v97;  // [bp-0x84]
    unsigned int v98;  // [bp-0x78]
    unsigned int v99;  // [bp-0x6c]
    unsigned int v100;  // [bp-0x60]
    char v101;  // [bp-0x54]
    unsigned int v102;  // [bp-0x4c]
    char v103;  // [bp-0x48]
    char v104;  // [bp-0x40]
    char v105;  // [bp-0x30]
    unsigned int v106;  // [bp-0x2c]
    unsigned int v107;  // [bp-0x14]
    unsigned int v108;  // [bp-0x8]
    unsigned int v109;  // [bp-0x4]
    unsigned int v110;  // [bp+0x0]
    st_40fad0_2 *v111;  // [bp+0x4]
    st_40fad0_0 *v112;  // [bp+0x8]
    unsigned int v113;  // [bp+0xc]
    char v114;  // [bp+0x10]
    unsigned int v115;  // [bp+0x14]

    v116 = v115;
    v117 = v112;
    v119 = v118;
    v46 = v111;
    v47 = v119;
    if (!v111)
    {
        return v172;
    }
    else if (!v117)
    {
        return v171;
    }
    else if (v117->field_4)
    {
        v45 = *(int *)&g_5eedbc;
        if (!v111->field_20 && !*(int *)&g_5eedbc)
            return v120;
        if (!IsWindow(v119))
        {
            v119 = 0;
            v47 = 0;
            g_5fca74(&g_5a2d7c);
        }
        v41 = v121;
        v40 = NULL;
        v39 = 20;
        v38 = v113;
        v37 = v119;
        v51 = 0;
        PostMessageW(v37, v38, v39, v40);
        if (v114 & 1)
        {
            v40 = L"Set Key --------";
            g_5fca74(v40);
            v39 = 60;
            v38 = 0;
            v53 = 0;
            sub_54b170(&v54, v38, v39);
            v122 = 1;
            v48 = 1;
            if (v116 == 0xff)
            {
                v122 = 16;
                v48 = 16;
            }
            v49 = 0;
            if (v122 > NULL)
            {
                do
                {
                    v46 = v116;
                    v123 = v116;
                    if (v123 == 0xff)
                    {
                        v123 = v47;
                        v46 = v123;
                    }
                    v124 = (v117->field_238 * 16 + v123) * 3;
                    if ((unsigned int)*(int *)&v117->padding_23c[4 + 8 * v124] <= 0)
                        continue;
                    idx = v117->padding_23c[4 + 8 * v124] - 1;
                    v49 = sub_40efd0();
                    (&v50)[idx] = v49;
                    if ((char)v49 == 6)
                    {
                        v48 = sub_445660();
                        if (!v48)
                            continue;
                        v126 = 0;
                        v42 = 0;
                        v127 = sub_40f7a0(v89);
                        v128 = 0;
                        k = 0;
                        v43 = 0;
                        if (v127 >= 2)
                        {
                            do
                            {
                                v126 += v89[k];
                                v42 = (char)v42 + v89[1 + k];
                                k += 2;
                            } while (k < v127 - 1);
                            v128 = v43;
                        }
                        if (k < v127)
                            v128 = v89[k];
                        v130 = v127 + 1;
                        (&v88)[v130] = 0x55 - v126 - (char)v42 - v128;
                        if ((unsigned int)v130 <= 381)
                        {
                            v89[2 + v130] = 0;
                            v89[1 + v130] = 0;
                            v89[v130] = 0;
                        }
                        g_5fca74(&g_5a2dc8, v46, idx);
                        (&v50)[idx] = idx * 0x100 | v49;
                        v131 = &v48->field_14;
                        v132 = v131;
                        do
                        {
                            v133 = v132;
                            v134 = v133 + 1;
                            v132 = v134;
                        } while (*v133);
                        v135 = (int)(v134 - (v131 + 1)) >> 1;
                        if (v135 > 15)
                            v135 = 15;
                        v90 = (char[31])((char)v135 * 2);
                        sub_54dc90(&v90[1], v131, v135 * 2);
                        v37 = &v90[0];
                        v36 = (idx * 3 + 6) * 128;
                        v35 = v44;
                    }
                    else
                    {
                        if ((char)v49 != 5)
                            continue;
                        v136 = 0;
                        *(char *)&v42 = 0;
                        v137 = sub_40f270();
                        v138 = 0;
                        l = 0;
                        if (v137 >= 2)
                        {
                            do
                            {
                                v136 += v87[l];
                                *(char *)&v42 = (char)v42 + v87[1 + l];
                                l += 2;
                            } while (l < v137 - 1);
                        }
                        if (l < v137)
                            v138 = v87[l];
                        v87[v137] = 0x55 - v136 - (char)v42 - v138;
                        g_5fca74(L"key data(key=%d, MatrixInx=%d):", v46, idx);
                        v37 = &v87[0];
                        v36 = (idx + 8) * 32;
                        v35 = v44;
                    }
                    if (!sub_448a50(v35, v36, v37) && !v41)
                        goto LABEL_410715;
                    Sleep(10);
                    v116 = v109;
                } while ((v47 += 1, (int)v47 < (int)v45));
            }
            if (g_5eee44)
                (&v49)[g_5eee44] = 9;
            g_5fca74(&g_5a2e50);
            i = 0;
            do
            {
                g_5fca74(&g_5a2e88, i, (&v50)[i]);
                i += 1;
            } while (i < 16);
            v37 = v45;
            if (!sub_449280(v44, v37) && !v42)
                goto LABEL_410715;
        }
        v34 = v141;
        PostMessageW(v34, v108, 0x3c, NULL);
        if ((char)v109 & 2)
        {
            g_5fca74(L"Set LED, inx=0x%x --------", v110);
            if ((char)v110 & 2 && g_6015a8->field_618)
            {
                v142 = v117->field_7b4;
                *(char *)&v40 = 0;
                *((char *)&v41 + 3) = 0;
                v79 = 0;
                v80 = 0;
                v84 = 0;
                v86 = 0;
                if (v117->field_7b4 == 1)
                {
                    v142 = 2;
                    goto LABEL_40ff51;
                }
                else if (v142 == 2)
                {
                    v142 = 1;
LABEL_40ff78:
                    *(char *)&v40 = (&g_5d4593)[v117->field_7b8];
                    *((char *)&v41 + 3) = (&g_5d459f)[v117->field_7bc];
                }
                else if (v142 == 3)
                {
                    v142 = 0;
                    *(char *)&v40 = (&g_5d4587)[v117->field_7b8];
                    *((char *)&v41 + 3) = (&g_5d457b)[v117->field_7bc];
                }
                else if (v142 == 4)
                {
                    v142 = 3;
LABEL_40ff51:
                    *(char *)&v40 = (&g_5d4593)[v117->field_7b8];
                    *((char *)&v41 + 3) = (&g_5d459f)[v117->field_7bc];
                }
                else
                {
                    if (v142 == 5)
                        goto LABEL_40ff78;
                    if (v142 == 6)
                    {
                        v142 = 7;
                        *(char *)&v40 = (&g_5d4593)[v117->field_7b8];
                        *((char *)&v41 + 3) = (&g_5d459f)[v117->field_7bc];
                    }
                    else if (!v142)
                    {
                        v142 = 4;
                    }
                }
                Sleep(10);
                if (v142 == 4)
                {
                    v144 = v143;
                    if (sub_448db0(&v79, 7) || v40)
                    {
                        v72 = 4;
                        v78 = 81 - v77 - v76 - v75 - v74 - v73;
                        Sleep(10);
                        v34 = 160;
                        v33 = v144;
                        if (sub_448a50(v33, v34, &v72))
                            goto LABEL_4100eb;
                        if (v37)
                            goto LABEL_4100ef;
                    }
                }
                else
                {
                    v145 = v117->field_7c0;
                    v83 = v40;
                    v84 = *(char *)((void*)&v41 + 3);
                    v81 = v117->field_7c1;
                    v146 = v117->field_7c2;
                    v80 = v145;
                    v82 = v146;
                    v85 = 0x55 - v146 - v81 - v145 - v142 - *(char *)((void*)&v41 + 3) - (char)v40;
                    v79 = v142;
                    if (sub_448a50(v143, 160, &v79) || v39)
                        goto LABEL_4100eb;
                }
            }
            else
            {
LABEL_4100eb:
                v144 = v38;
LABEL_4100ef:
                v147 = v107;
                v148 = v37;
                if ((char)v147 & 4 && g_6015a8->field_614)
                {
                    Sleep(10);
                    v66 = 0;
                    v70 = 0;
                    v71 = 0;
                    v149 = v117->field_77c;
                    if (!v117->field_77c)
                    {
                        v65 = v149;
                        v66 = 0x55;
                    }
                    else
                    {
                        v65 = v149;
                        v150 = (&g_5d456f)[v117->field_784];
                        v66 = 0x55 - v149;
                        v67 = v150;
                        v70 = 0x55 - v117->field_780;
                        v68 = 0x55 - v150;
                        v69 = v117->field_780;
                    }
                    v32 = v144;
                    if (sub_448a50(v32, 76, &v65) || v148)
                        goto LABEL_4101a8;
                }
                else
                {
LABEL_4101a8:
                    if (!((char)v147 & 1) || !g_6015a8->field_61c)
                        goto LABEL_4102bb;
                    Sleep(10);
                    v56 = 0;
                    v60 = 0;
                    v64 = 0;
                    v151 = v117->field_7ec;
                    v55 = 0;
                    v59 = v151;
                    v60 = 0x55 - v151;
                    if (!v151)
                    {
                        v31 = &v59;
                        v30 = 88;
                        v29 = v144;
                        if (sub_448a50(v29, v30, v31))
                            goto LABEL_4102ac;
                        if (v148)
                            goto LABEL_4102bb;
                    }
                    else
                    {
                        v152 = v117->field_7fa;
                        v153 = v117->field_7f8;
                        v56 = v117->field_7f9;
                        v57 = v152;
                        v55 = v153;
                        v61 = (&g_5d459f)[v117->field_7f4];
                        v154 = v117->field_7f0;
                        v62 = 0x55 - (&g_5d459f)[v117->field_7f4];
                        v31 = &v55;
                        v64 = 0x55 - v154;
                        v30 = 84;
                        v29 = v144;
                        v58 = 0x55 - v152 - v117->field_7f9 - v153;
                        v63 = v154;
                        if (sub_448a50(v29, v30, v31) || v148)
                            goto LABEL_4102ac;
                    }
                }
            }
        }
        else
        {
LABEL_4102ac:
            v147 = v106;
            v148 = v33;
            v144 = v34;
LABEL_4102bb:
            if (v105 & 4 && g_6015a8->field_600)
            {
                g_5fca74(L"Set DPI --------");
                v28 = 10;
                if (v147 == 0xff)
                {
                    Sleep(v28);
                    v25 = &v117->field_6d8;
                    v24 = 0xff;
                    if (!sub_449040(v144, v24, v25, g_6015a8->field_10) && !v31)
                        goto LABEL_410715;
                }
                else
                {
                    Sleep(v28);
                    v24 = 1 << ((char)v147 & 31);
                    if (!sub_449040(v144, v24, &v117->field_6d8, 1) && !v148)
                        goto LABEL_410715;
                }
            }
            if (v104 & 64 && g_6015a8->field_600)
            {
                g_5fca74(L"Set DPI Color --------");
                if (v147 == 0xff)
                {
                    v155 = g_6015a8->field_10;
                    index = 0;
                    if (v155 > NULL)
                    {
                        v157 = &v117->field_6e0;
                        do
                        {
                            (&v52)[index] = *v157;
                            index += 1;
                            v157 += 4;
                        } while (index < v155);
                    }
                    Sleep(10);
                    v21 = v155;
                    v20 = v32;
                }
                else
                {
                    v52 = (&v117->field_6e0)[4 * v147];
                    Sleep(10);
                    v21 = 1;
                    v20 = v32;
                }
                if (!sub_448f20(v20, v21) && !v29)
                    goto LABEL_410715;
            }
            PostMessageW(v31, v102, 0x46, NULL);
            if (v103 & 128)
            {
                Sleep(10);
                v158 = v117->field_760;
                v159 = v30;
                v27 = 0x55 - v158;
                v17 = 2;
                v26 = v158;
                v160 = v24;
                if (!sub_448a50(v159, v17, &v26) && !v160)
                    goto LABEL_410715;
            }
            else
            {
                v160 = v29;
                v159 = v30;
            }
            if (v101 & 16)
            {
                Sleep(10);
                v161 = g_5d4010;
                v23 = 0x55 - v161;
                v14 = 4;
                v22 = v161;
                if (!sub_448a50(v159, v14, &v22) && !v160)
                    goto LABEL_410715;
            }
            if (v100 & 0x200)
            {
                Sleep(10);
                v162 = v117->field_764;
                v19 = 0x55 - v162;
                v11 = 10;
                v18 = v162;
                if (!sub_448a50(v159, v11, &v18) && !v160)
                    goto LABEL_410715;
            }
            if (v99 & 0x400)
            {
                Sleep(10);
                v163 = v117->field_76c;
                v16 = 0x55 - v163;
                v8 = 175;
                v15 = v163;
                if (!sub_448a50(v159, v8, &v15) && !v160)
                    goto LABEL_410715;
            }
            if (v98 & 0x800)
            {
                Sleep(10);
                v164 = v117->field_768;
                v13 = 0x55 - v164;
                v4 = 177;
                v12 = v164;
                if (!sub_448a50(v159, v4, &v12) && !v160)
                    goto LABEL_410715;
            }
            if (v97 & 0x1000)
            {
                Sleep(10);
                v165 = v117->field_774;
                v10 = 0x55 - v165;
                v3 = 169;
                v1 = v159;
                v9 = v165;
                if (!sub_448a50(v1, v3, &v9) && !v160)
                    goto LABEL_410715;
            }
            if (v96 & 0x4000)
            {
                Sleep(10);
                v166 = 1717986919 * v117->field_770 >> 0x22;
                v167 = (char)(v166 >> 31) + (char)v166;
                v6 = 0x55 - v167;
                v0 = 173;
                v5 = v167;
                if (!sub_448a50(v159, v0, &v5) && !v160)
                    goto LABEL_410715;
            }
            if (!(v95 & 32) || (Sleep(10), sub_4493c0(v159) || v160))
            {
                v1 = v1;
                if (v94 & 0x10000)
                {
                    Sleep(10);
                    v168 = v117->field_778;
                    v2 = _INSERT(v1, 1, 0x55 - v168);
                    *(char *)&v2 = v168;
                    v1 = v2;
                    if (!sub_448a50(v159, 179, &v1) && !(v1 = v2, v160))
                        goto LABEL_410715;
                }
                PostMessageW(v3, v92, 0x50, NULL);
                if (g_5eedd4 && ((char)v93 & 8 || v93 & 0x100))
                    sub_426a70(&v117->field_6c0);
                PostMessageW(v3, v92, 0x5a, NULL);
                if (!(v93 & 0x100) || sub_4485a0(0) || v0)
                {
                    v7 = 1;
                    if (v1)
                    {
                        PostMessageW(v1, v91, 0x64, NULL);
                        Sleep(500);
                    }
                }
            }
        }
LABEL_410715:
        iter = g_5d5de0;
        g_6015ac = 0;
        if (!g_5d5de0)
            return sub_547c0f();
        do
        {
            if (iter->field_0)
                iter->field_0->field_64 = 0;
        } while ((iter = iter->field_4, iter));
        return sub_547c0f();
    }
    else
    {
        return v170;
    }
}

