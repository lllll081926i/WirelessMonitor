class Jo {
  advancedKeysSdkMap;
  success = false;
  keyBoard;
  constructor(e) {
    ((this.keyBoard = e),
      (this.advancedKeysSdkMap = {
        1: this.keyBoard.setHigherKeyDKS,
        2: this.keyBoard.setHigherKeyMPT,
        3: this.keyBoard.setHigherKeyMT,
        4: this.keyBoard.setHigherKeyTGL,
        5: this.keyBoard.setHigherKeyEND,
        6: this.keyBoard.setHigherKeySOCD,
        7: this.keyBoard.setHigherKeyRS,
        0: this.keyBoard.setHigherKeyNONE,
      }));
  }
  encryptData(e, t) {
    try {
      const r = JSON.stringify(e);
      return qo.AES.encrypt(r, t).toString();
    } catch (e) {
      throw new Error(`加密数据失败: ${e.message}`);
    }
  }
  async exportConfiguration(e, t) {
    try {
      const r = { data: this.encryptData(e, Zo) };
      console.log("exportData: ", r);
      const i = new Blob([JSON.stringify(r)], { type: "application/json" }),
        n = URL.createObjectURL(i),
        o = document.createElement("a");
      ((o.href = n),
        (o.download = t),
        document.body.appendChild(o),
        o.click(),
        document.body.removeChild(o),
        URL.revokeObjectURL(n));
    } catch (e) {
      throw new Error(`导出文件失败: ${e.message}`);
    }
  }
  async exportConfigurationData(t) {
    try {
      const r = JSON.stringify(t),
        i = pako.deflate(r, { gzip: !0 }),
        n = Array.from(i)
          .map((e) => String.fromCharCode(e))
          .join(""),
        o = btoa(n);
      console.log("base64", o);
      const s = { data: this.encryptData(o, Zo) };
      return (console.log("exportData: ", s), s);
    } catch (e) {
      throw new Error(`导出文件失败: ${e.message}`);
    }
  }
  async exportNOEncryptConfiguration(e, t) {
    try {
      const r = new Blob([JSON.stringify(e)], { type: "application/json" }),
        i = URL.createObjectURL(r),
        n = document.createElement("a");
      ((n.href = i),
        (n.download = t),
        document.body.appendChild(n),
        n.click(),
        document.body.removeChild(n),
        URL.revokeObjectURL(i));
    } catch (e) {
      throw new Error(`导出文件失败: ${e.message}`);
    }
  }
  async importNOEncryptConfiguration(e, t, r) {
    try {
      return new Promise((i, n) => {
        const o = new FileReader();
        ((o.onload = async (e) => {
          try {
            const o = e.target?.result,
              s = JSON.parse(o);
            if (
              (Array.isArray(s.keyboards) && (s.keyboards = s.keyboards.flat()),
              r.pid !== s.system.pid || r.vid !== s.system.vid)
            )
              return (n(new Error("导入的键盘型号与当前键盘型号不一致")), !1);
            const a = await this.setImportData(s, t);
            i(a);
          } catch (e) {
            n(new Error(`解析文件失败: ${e.message}`));
          }
        }),
          (o.onerror = () => n(new Error("读取文件失败"))),
          o.readAsText(e));
      });
    } catch (e) {
      throw new Error(`导入文件失败: ${e.message}`);
    }
  }
  async importConfiguration(e, t, r) {
    try {
      return new Promise((i, n) => {
        const o = new FileReader();
        ((o.onload = async (e) => {
          try {
            const o = e.target?.result,
              s = JSON.parse(o),
              a = JSON.parse(qo.AES.decrypt(s.data, Zo).toString(qo.enc.Utf8));
            if (
              (Array.isArray(a.keyboards) && (a.keyboards = a.keyboards.flat()),
              r.pid !== a.system.pid || r.vid !== a.system.vid)
            )
              return (n(new Error("导入的键盘型号与当前键盘型号不一致")), !1);
            const c = await this.setImportData(a, t, r);
            i(c);
          } catch (e) {
            n(new Error(`解析文件失败: ${e.message}`));
          }
        }),
          (o.onerror = () => n(new Error("读取文件失败"))),
          o.readAsText(e));
      });
    } catch (e) {
      throw new Error(`导入文件失败: ${e.message}`);
    }
  }
  async importConfigurationData(t, r, i) {
    try {
      return new Promise((n, o) => {
        (async () => {
          try {
            const s = JSON.parse(t),
              a = qo.AES.decrypt(s, Zo);
            if (
              (console.log("decryptedObj", a),
              !a || "function" != typeof a.toString)
            )
              throw new Error("解密失败，请检查数据是否正确");
            const c = JSON.parse(a.toString(qo.enc.Utf8));
            if ((console.log("decryptedStr", c), !c))
              throw new Error("解密后数据为空，请检查密钥是否正确");
            let l,
              u = c;
            for (u = u.replace(/-/g, "+").replace(/_/g, "/"); u.length % 4;)
              u += "=";
            try {
              const t = atob(u),
                r = new Uint8Array(t.length);
              for (let e = 0; e < t.length; e++) r[e] = t.charCodeAt(e);
              try {
                const t = pako.inflate(r, { to: "string", gzip: !0 });
                l = JSON.parse(t);
              } catch {
                try {
                  const t = pako.inflate(r, { to: "string" });
                  l = JSON.parse(t);
                } catch {
                  l = JSON.parse(c);
                }
              }
            } catch {
              try {
                const t = c.split(""),
                  r = new Uint8Array(t.length);
                for (let e = 0; e < t.length; e++)
                  r[e] = 255 & t[e].charCodeAt(0);
                const i = pako.ungzip(r, { to: "string" });
                l = JSON.parse(i);
              } catch {
                l = JSON.parse(c);
              }
            }
            if (
              (Array.isArray(l.keyboards) && (l.keyboards = l.keyboards.flat()),
              i.pid !== l.system.pid || i.vid !== l.system.vid)
            )
              return void o(new Error("导入的键盘型号与当前键盘型号不一致"));
            const h = await this.setImportData(l, r, i);
            n(h);
          } catch (e) {
            o(new Error(`解析文件失败: ${e.message}`));
          }
        })();
      });
    } catch (e) {
      throw new Error(`导入文件失败: ${e.message}`);
    }
  }
  async importNOEncryptConfigurationData(e, t, r) {
    try {
      return new Promise((i, n) => {
        (async () => {
          try {
            const o = e;
            if (
              (Array.isArray(o.keyboards) && (o.keyboards = o.keyboards.flat()),
              r.pid !== Number(o.system.pid) || r.vid !== Number(o.system.vid))
            )
              return void n(new Error("导入的键盘型号与当前键盘型号不一致"));
            const s = await this.setImportData(o, t, r);
            i(s);
          } catch (e) {
            n(new Error(`解析文件失败: ${e.message}`));
          }
        })();
      });
    } catch (e) {
      throw new Error(`导入文件失败: ${e.message}`);
    }
  }
  async setImportData(e, t, r) {
    console.log("data: ", e);
    try {
      const { v2light: n, keyboards: o, macro: s, system: a } = e,
        c = o.flat();
      return (
        c.forEach((e, i) => {
          t[i] &&
            t[i].performance &&
            (("v1" !== a?.isAxisStatus && "v2" !== a?.isAxisStatus) ||
              ("v1" !== r?.isAxisStatus && "v2" !== r?.isAxisStatus) ||
              (a?.isAxisStatus !== r?.isAxisStatus &&
                ("v2" === r?.isAxisStatus
                  ? ((e.performance.axis = 0),
                    (e.performance.axisV2Id = t[i].performance.axisV2Id),
                    (e.performance.axisCoefficient =
                      t[i].performance.axisCoefficient),
                    (e.performance.axisRangeMax =
                      t[i].performance.axisRangeMax))
                  : "v1" === r?.isAxisStatus &&
                    ((e.performance.axis = t[i].performance.axis),
                    (e.performance.axisV2Id = 0),
                    (e.performance.axisCoefficient = 0),
                    (e.performance.axisRangeMax = 0)))));
        }),
        await this.setAllLightingAndCustom(n),
        await this.setMacro(s.v2list),
        await ((i = 500),
        new Promise((e) => {
          setTimeout(e, i);
        })),
        await this.setKeyboards(c, a),
        { success: !0 }
      );
    } catch (e) {
      return { success: false, error: e.message };
    }
    var i;
  }
  async setAllLightingAndCustom(e) {
    const t = [];
    for (const r in e)
      if (Object.prototype.hasOwnProperty.call(e, r)) {
        const i = e[r];
        if (i && i.customLight) {
          const {
            area: e,
            open: n,
            mode: o,
            luminance: s,
            speed: a,
            direction: c,
            selectStaticColor: l,
          } = i.light;
          (t.push(
            this.keyBoard.setLightingBase({
              area: e,
              config: "Base",
              data: {
                open: n,
                mode: o,
                luminance: s,
                speed: a,
                direction: c,
                selectStaticColor: l,
              },
              lamp: i.lamp,
            }),
          ),
            [
              "Decorate1",
              "Decorate2",
              "Decorate3",
              "Decorate4",
              "Decorate5",
            ].includes(r)
              ? t.push(
                  this.keyBoard.setDecorate1Custom({
                    area: e,
                    protocol: "Custom",
                    data: i.customLight,
                  }),
                )
              : t.push(
                  this.keyBoard.setLightingCustom({
                    area: e,
                    protocol: "Custom",
                    data: i.customLight,
                  }),
                ));
        }
        if (i && i.paletteLight) {
          const { area: e } = i.light;
          t.push(
            this.keyBoard.setLightingPalette({
              area: e,
              config: "Palette",
              data: i.paletteLight,
            }),
          );
        }
      }
    const r = await Promise.all(t);
    console.log("setAllLightingCustom results:", r);
  }
  async setKeyboards(e, t) {
    try {
      const r = [],
        { currentKeyboardSystem: i } = t;
      for (const t of e) {
        const {
            performance: e,
            advancedKeys: n,
            customKeys: o,
            row: s,
            col: a,
          } = t,
          c = await this.setPerformance(e, s, a).catch((e) => ({ error: e }));
        await this.keyBoard.setSystemType("WIN");
        const l = await this.setCustomKeys(s, a, o.win).catch((e) => ({
          error: e,
        }));
        await this.keyBoard.setSystemType("MAC");
        const u = await this.setCustomKeys(s, a, o.mac).catch((e) => ({
          error: e,
        }));
        await this.keyBoard.setSystemType(i);
        const h = await this.setAdvancedKeys(s, a, n).catch((e) => ({
          error: e,
        }));
        r.push({
          performanceRes: c,
          winCustomKeysRes: l,
          macCustomKeysRes: u,
          advancedKeysRes: h,
        });
      }
      const n = await Promise.allSettled(r);
      return (
        n.forEach((e, t) => {
          "fulfilled" === e.status
            ? console.log(`Keyboard ${t} results: `, e.value)
            : console.error(`Keyboard ${t} failed: `, e.reason);
        }),
        n
      );
    } catch (e) {
      console.error("setKeyboards error: ", e);
    }
  }
  async setPerformance(e, t, r) {
    const {
      pressDeadStroke: i,
      normalPress: n,
      normalRelease: o,
      rtFirstTouch: s,
      rtPress: a,
      rtRelease: c,
      releaseDeadStroke: l,
      mode: u,
      axis: h,
      axisV2Id: d,
      axisCoefficient: g,
      axisRangeMax: p,
    } = e;
    console.log("setPerformance111: ", {
      row: t,
      col: r,
      mode: u,
      normalPress: n,
      normalRelease: o,
      rtFirstTouch: s,
      rtPress: a,
      rtRelease: c,
      pressDeadStroke: i,
      releaseDeadStroke: l,
      axis: h || 0,
      calibrate: 0,
      axisV2Id: d || 0,
      axisCoefficient: g || 0,
      axisRangeMax: p || 0,
    });
    return [
      this.keyBoard.setPerformance({
        row: t,
        col: r,
        mode: u,
        normalPress: n,
        normalRelease: o,
        rtFirstTouch: s,
        rtPress: a,
        rtRelease: c,
        pressDeadStroke: i,
        releaseDeadStroke: l,
        axis: h || 0,
        calibrate: 0,
        axisV2Id: d || 0,
        axisCoefficient: g || 0,
        axisRangeMax: p || 0,
      }),
    ];
  }
  async setAdvancedKeys(e, t, r) {
    try {
      const {
        advancedType: i,
        dks: n,
        mpt: o,
        mt: s,
        tgl: a,
        end: c,
        socd: l,
        rs: u,
      } = r;
      if (0 === i || "" === i) {
        const r = this.advancedKeysSdkMap[0];
        return await r({ row: e, col: t, mode: "NONE", data: { mode: 0 } });
      }
      const h = this.advancedKeysSdkMap[i];
      let d;
      if (1 === i) {
        const { dks: r, trps: i, db: o, db2: s } = n,
          a = { kcs: [...r], trps: [...i], dbs: [o, s] };
        d = await h({ row: e, col: t, data: a });
      } else if (2 === i) {
        const { dks: r, dbs: i } = o,
          n = { kcs: [...r], dbs: [...i] };
        d = await h({ row: e, col: t, data: n });
      } else if (3 === i) {
        const { delay: r, dksAll: i } = s.mt,
          n = { time: r, kcs: [...i] };
        d = await h({ row: e, col: t, data: n });
      } else if (4 === i) {
        const { kc: r, delay: i } = a.tgl,
          n = { kcs: r, delay: i };
        d = await h({ row: e, col: t, mode: "TGL", data: n });
      } else if (5 === i) {
        const { dks: r, delay: i } = c.end,
          n = { kcs: [...r], delay: i };
        d = await h({ row: e, col: t, mode: "END", data: n });
      } else if (6 === i) {
        const { row2: r, col2: i, kcs: n, delay: o } = l.socd,
          s = {
            row: e,
            col: t,
            row2: r,
            col2: i,
            socdMode: l.socdMode,
            delay: o,
            kcs: n,
          };
        d = await h(s);
      } else if (7 === i) {
        const { row2: r, col2: i, kcs: n, delay: o } = u.rs,
          s = {
            row: e,
            col: t,
            mode: "RS",
            data: { row2: r, col2: i, delay: o, kcs: n },
          };
        d = await h(s);
      }
      return d;
    } catch (e) {
      throw (
        console.log("error: ", e),
        new Error(`高级键设置失败: ${e.message}`)
      );
    }
  }
  async setCustomKeys(e, t, r) {
    const { fn0: i, fn1: n, fn2: o, fn3: s } = r,
      a = [];
    for (let r = 0; r < 4; r++) {
      const c = [i, n, o, s][r];
      if (c) {
        const { bindKeyValue: i } = c,
          n = await this.keyBoard.setKeyCode({
            row: e,
            col: t,
            layer: r,
            keycode: i,
          });
        a.push(Promise.resolve(n));
      } else a.push(Promise.resolve(null));
    }
    return await Promise.allSettled(a);
  }
  async setMacro(e) {
    for (const t of e) {
      const {
          data: e,
          mode: r,
          macroId: i,
          valid: n,
          actNum: o,
          repNum: s,
        } = t,
        a = n ? 1 : 0;
      if (
        (await this.keyBoard.setMacroMode({
          actNum: o,
          repNum: s,
          mode: r,
          macroId: i,
          valid: a,
        }),
        e && e.length > 0)
      ) {
        const t = Math.ceil(e.length / 15),
          r = Array.from({ length: t }, (t, r) =>
            this.keyBoard.setMacroData({
              macroId: i,
              offset: r,
              actions: e.slice(15 * r, 15 * (r + 1)),
            }),
          );
        await Promise.all(r);
      }
    }
  }
  async setImportConfigName(e) {
    const { configName: t } = e,
      { value: r } = await this.keyBoard.getConfig();
    await this.keyBoard.setConfigName(r, t);
  }
}