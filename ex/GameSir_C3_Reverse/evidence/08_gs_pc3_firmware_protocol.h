#ifndef __GS_PC3__
#define __GS_PC3__

#include "hw_config.h"
#if (T3XS == 1) || (G3V2 == 1)

#include <stdint.h>
#include <stdbool.h>
#include <string.h>
#include "app/key_typedef.h"
#include "app/gamepad/gamepad_typedef.h"
#include "app/gamepad/app_gamepad_key.h"
#include  "api/api_log.h"
#include "api/bt/api_bt.h"
#include  "api/api_tick.h"
#include  "utils/check_sum.h"

#ifdef __INTELLISENSE__
#define GS_ENUM_PACKED
#else
#define GS_ENUM_PACKED __attribute__((packed))
#endif

#define GS_CMD_MAP(cmd) {cmd, cmd##_FN, cmd##_LOAD, cmd##_SAVE, #cmd}


#define GS_CMD_STUB_LOAD(cmd) \
__weak gs3_ret_t cmd##_LOAD(void *load_cfg, void* cmd_data, uint16_t len){ \
    return gs_cmd_not_support_load(load_cfg); \
}

#define GS_CMD_STUB_SAVE(cmd) \
__weak gs3_ret_t cmd##_SAVE(void *load_cfg, void* cmd_data, uint16_t len){ \
    return gs_cmd_not_support_save(load_cfg); \
}


#pragma pack(1)

// 错误码定义
typedef enum GS_ENUM_PACKED {
    GS3_RET_SUCCESS = 0,
	GS3_RET_NOT_SUPPORT = 1,
    GS3_RET_PARAM_ERROR = 2,
	GS3_RET_INVALID_PARAM = 3,
	EMAX = 0xff,
} gs3_ret_t;


typedef enum GS_ENUM_PACKED {
    GS_CMD_NONE,                       // id=0: 仅占位不使用
    GS_CMD_GetDeviceInfo,              // id=1: 请求: 无，响应: SAPJOYUNI_DEVICEINFO
    GS_CMD_GetMacAddress,              // id=2: 请求: 无，响应: SAPJOY_MAC
    GS_CMD_GetVersion,                 // id=3: 请求: 无，响应: SAPJOY_VERSION
    GS_CMD_SetCustomCalibration,       // id=4: 请求: CustomCalibrationCommand, 响应: 无
    GS_CMD_GetCustomCalibration,       // id=5: 请求: 无，响应: CustomCalibrationStatus
    GS_CMD_SetDPadParam,               // id=6: 请求: SAPJOYUNI_DPADPARAM，响应: 无
    GS_CMD_GetDPadParam,               // id=7: 请求: 无，响应: SAPJOYUNI_DPADPARAM
    GS_CMD_SetABXYRotationTest,        // id=8: 请求: unsigned char mode // 0 - Xbox, 1 - NS，响应: 无
    GS_CMD_SetKeyMappingHSV,           // id=9: 请求: SAPJOYUNI_KEYMAPPING_HSV，响应: 无
    GS_CMD_GetKeyMappingHSV,           // id=10: 请求: 无，响应: SAPJOYUNI_KEYMAPPING_HSV
    GS_CMD_SetLightColorTest,          // id=11: 请求: SAPJOYUNI_LIGHTCOLORTEST，响应: 无
    GS_CMD_SetLightParam,              // id=12: 请求: SAPJOYUNI_LIGHTPARAM，响应: 无
    GS_CMD_GetLightParam,              // id=13: 请求: 无，响应: SAPJOYUNI_LIGHTPARAM
    GS_CMD_SetLightColorHSV,           // id=14: 请求: SAPJOYUNI_LIGHTCOLOR_HSV，响应: 无
    GS_CMD_GetLightColorHSV,           // id=15: 请求: SAPJoyUniLightName，响应: SAPJOYUNI_LIGHTCOLOR_HSV
    GS_CMD_RecordMacro,                // id=16: 请求: RecordMacroParam，响应: 无
    GS_CMD_SetMacroStep,               // id=17: 请求: SAPJOYUNI_MACROSTEP，响应: 无
    GS_CMD_GetMacroStep,               // id=18: 请求: MacroStep，响应: SAPJOYUNI_MACROSTEP
    GS_CMD_SetStickCurveHSV,           // id=19: 请求: SAPJOYUNI_STICKCURVE_HSV，响应: 无
    GS_CMD_GetStickCurveHSV,           // id=20: 请求: SAPJoyUniStick，响应: SAPJOYUNI_STICKCURVE_HSV
    GS_CMD_SetStickMapping,            // id=21: 请求: SAPJOYUNI_STICKMAPPING，响应: 无
    GS_CMD_GetStickMapping,            // id=22: 请求: SAPJoyUniStick，响应: SAPJOYUNI_STICKMAPPING
    GS_CMD_SetTriggerParam,            // id=23: 请求: SAPJOYUNI_TRIGGERPARAM，响应: 无
    GS_CMD_GetTriggerParam,            // id=24: 请求: SAPJoyUniTrigger，响应: SAPJOYUNI_TRIGGERPARAM
    GS_CMD_SetVibrateTest,             // id=25: 请求: SAPJOYUNI_VIBRATETEST，响应: 无
    GS_CMD_SetVibrateLevel,            // id=26: 请求: SAPJOYUNI_VIBRATEPARAM，响应: 无
    GS_CMD_GetVibrateLevel,            // id=27: 请求: 无，响应: SAPJOYUNI_VIBRATEPARAM
    GS_CMD_SetGamepadStateReport,      // id=28: 请求: unsigned char enable，响应: 无
    GS_CMD_SetMotionSenseCurveHSV,     // id=29: 请求: SAPJOYUNI_MOTIONSENSECURVE_HSV，响应: 无  // 之前型号未用到
    GS_CMD_GetMotionSenseCurveHSV,     // id=30: 请求: SAPJoyUniMotionSenseType，响应: SAPJOYUNI_MOTIONSENSECURVE_HSV  // 之前型号未用到
    GS_CMD_SetMotionSenseMapping,      // id=31: 请求: SAPJOYUNI_MOTIONSENSEMAPPING，响应: 无    // 之前型号未用到
    GS_CMD_GetMotionSenseMapping,      // id=32: 请求: SAPJoyUniMotionSenseType，响应: SAPJOYUNI_MOTIONSENSEMAPPING    // 之前型号未用到
    GS_CMD_SetConfigPage,              // id=33: 请求: unsigned char pageID，响应: 无            // 之前型号未用到
    GS_CMD_GetConfigPage,              // id=34: 请求: unsigned char pageID，响应:              // 之前型号未用到
    GS_CMD_SaveConfigPage,             // id=35: 请求: 无，响应: 无                              // 之前型号未用到
    GS_CMD_ResetConfigPage,            // id=36: 请求: 无，响应: 无                              // 之前型号未用到
    GS_CMD_SetDeviceType,              // id=37: 请求: SAPJOYUNI_DEVICETYPE，响应: 无           // 之前型号未用到
    GS_CMD_GetDeviceType,              // id=38: 请求: 无，响应: SAPJOYUNI_DEVICETYPE
    GS_CMD_SetStickTriggerCalibration, // id=39: 请求: unsigned char mode，响应: 无            // 之前型号未用到
    GS_CMD_GetStickTriggerCalibration, // id=40: 请求: 无，响应: unsigned char mode            // 之前型号未用到
    GS_CMD_SetGyroscopeCalibration,    // id=41: 请求: unsigned char mode，响应: 无            // 之前型号未用到
    GS_CMD_GetGyroscopeCalibration,    // id=42: 请求: 无，响应: unsigned char mode            // 之前型号未用到
    GS_CMD_SetISPMode,                 // id=43: 请求: 无，响应: 无                            // 之前型号未用到
    GS_CMD_SetPairMode,                // id=44: 请求: 无，响应: 无                            // 之前型号未用到
    GS_CMD_SetGamepadParam,            // id=45: 请求: SAPJOYUNI_GAMEPADPARAM，响应: 无
    GS_CMD_GetGamepadParam,            // id=46: 请求: 无，响应: SAPJOYUNI_GAMEPADPARAM
    GS_CMD_SetReportRate,              // id=47: 请求: unsigned short，响应: 无
    GS_CMD_GetReportRate,              // id=48: 请求: 无，响应: unsigned short
} GS_CMD;



typedef enum GS_ENUM_PACKED {
    GS_B = 0,
    GS_A = 1,
    GS_Y = 2,
    GS_X = 3,
    GS_L1 = 4,
    GS_L2 = 5,
    GS_L3 = 6,
    GS_R1 = 7,
    GS_R2 = 8,
    GS_R3 = 9,
    GS_Minus = 10,
    GS_Plus = 11,
    GS_DPadLeft = 12,
    GS_DPadRight = 13,
    GS_DPadUp = 14,
    GS_DPadDown = 15,

    GS_InnerLStickLeft = 0xEF,
    GS_InnerLStickRight = 0xF3,
    GS_InnerLStickUp = 0xF1,
    GS_InnerLStickDown = 0xF5,
    GS_InnerLStickUpLeft = 0xF0,
    GS_InnerLStickUpRight = 0xF2,
    GS_InnerLStickDownLeft = 0xF6,
    GS_InnerLStickDownRight = 0xF4,

    GS_InnerRStickLeft = 0xF7,
    GS_InnerRStickRight = 0xFB,
    GS_InnerRStickUp = 0xF9,
    GS_InnerRStickDown = 0xFD,
    GS_InnerRStickUpLeft = 0xF8,
    GS_InnerRStickUpRight = 0xFA,
    GS_InnerRStickDownLeft = 0xFE,
    GS_InnerRStickDownRight = 0xFC,

    GS_OuterLStickLeft = 24,
    GS_OuterLStickRight = 25,
    GS_OuterLStickUp = 26,
    GS_OuterLStickDown = 27,
    GS_OuterRStickLeft = 28,
    GS_OuterRStickRight = 29,
    GS_OuterRStickUp = 30,
    GS_OuterRStickDown = 31,
    GS_GyroLeft = 32,
    GS_GyroRight = 33,
    GS_GyroUp = 34,
    GS_GyroDown = 35,
    GS_M1 = 36,
    GS_M2 = 37,
    GS_M3 = 38,
    GS_M4 = 39,
    GS_M5 = 40,
    GS_M6 = 41,
    GS_M7 = 42,
    GS_M8 = 43,
    GS_M9 = 44,
    GS_M10 = 45,
    GS_NC = 255,
} SAPJoyUniKey;

typedef enum GS_ENUM_PACKED {
    S0 = 0,
    S1,
    S2,
    S3,
    S4,
    S5,
    S6,
    S7,
    S8,
    S9,
    S10,
    S11,
    Clear = 0xff
} SAPJoyUniMacroIndex;

typedef enum GS_ENUM_PACKED {
    Off = 0,
    OneShot,
    Hold,
    AlwaysOn
} SAPJoyUniTriggerMode;
/**
 * @brief 宏循环类型
 */
typedef enum GS_ENUM_PACKED {
    Once = 0,
    Cycle
} SAPJoyUniMacroLoop;
/**
 * @brief 宏步骤的映射类型
 */
typedef enum GS_ENUM_PACKED {
    Vacant = 0,
    Joystick,
    Keyboard,
    Mice,
    Media
} SAPJoyUniMacroMappingType;
/**
 * @brief 摇杆部位
 */
typedef enum GS_ENUM_PACKED {
    Left = 0,
    Right
} SAPJoyUniStick,
                              SAPJoyUniTrigger;
/**
 * @brief Default为默认生效配置，Page1为Shift页，按下某个按键可临时切换到该配置
 */
typedef enum GS_ENUM_PACKED {
    Default = 0,
    Page1
} SAPJoyUniPage;
/**
 * @brief 按键触发启用Toggle模式
 */
typedef enum GS_ENUM_PACKED {
    Close = 0,
    Open
} SAPJoyUniToggle;
/**
 * @brief 方向反转
 */
typedef enum GS_ENUM_PACKED {
    Positive = 0,
    Negative
} SAPJoyUniDirection;
/**
 * @brief 扳机模式
 * @details
 * - Linear:线性模式
 * - AdaptiveFast:自适应快速模式
 * - FixedFast:固定快速模式
 */
typedef enum GS_ENUM_PACKED {
    Linear = 0,
    AdaptiveFast,
    FixedFast
} SAPJoyUniTriggerType;
/**
 * @brief 体感映射类型
 * @details
 * - MappingOff:无映射
 * - MappingLeftStick:左摇杆
 * - MappingRightStick:右摇杆
 * - MappingKey:按键
 */
typedef enum GS_ENUM_PACKED {
    MappingOff = 0,
    MappingLeftStick,
    MappingRightStick,
    MappingKey
} SAPJoyUniMotionSenseMode;
/**
 * @brief 体感模式的枚举
 * @details
 * - Shooting:射击模式, 角速度
 * - Racing:赛车模式，重力加速度
 */
typedef enum GS_ENUM_PACKED {
    Shooting = 0,
    Racing
} SAPJoyUniMotionSenseType;
/**
 * @brief 体感射击模式的枚举
 * @details
 * - YZCtrl:YZ轴控制 Pitch+Yaw
 * - XYCtrl:XY轴控制 Pitch+Roll
 * - XYZCtrl:XYZ轴控制 Pitch+Roll+Yaw
 */
typedef enum GS_ENUM_PACKED {
    YZCtrl = 0,
    XYCtrl,
    XYZCtrl
} SAPJoyUniMotionSenseShootingMode;
/**
 * @brief Turbo档位
 * @details
 * - TurboOff:关闭
 * - TurboA:TurboA
 * - TurboB:TurboB
 * - TurboC:TurboC
 */
typedef enum GS_ENUM_PACKED {
    TurboOff = 0,
    TurboA,
    TurboB,
    TurboC
} SAPJoyUniTurboMode;
/**
 * @brief 振动模式
 */
typedef enum GS_ENUM_PACKED {
    Native = 0,
    TriggerSync,
    GripSync
} SAPJoyUniVibrateMode;
/**
 * @brief 灯光模式
 * @details
 * - LightOff:关闭
 * - LightAlwaysOn:常亮
 * - LightBreathing:呼吸灯
 * - LightPhantomColor:幻影色
 * - LightStreamer:流光
 * - LightRadar:雷达
 */
typedef enum GS_ENUM_PACKED {
    LightOff = 0,
    LightAlwaysOn,
    LightBreathing,
    LightPhantomColor,
    LightStreamer,
    LightRadar
} SAPJoyUniLightMode;
/**
 * @brief 控制灯光
 * @details
 * - HomeLight:Home灯
 * - PedestalLight:台灯
 * - LeftLight:左灯
 * - RightLight:右灯
 * - PanelLight:面板灯
 * - ABXYLight:A/B/X/Y灯
 * - BAYXLight:B/A/Y/X灯
 */
typedef enum GS_ENUM_PACKED {
    HomeLight = 0,
    PedestalLight,
    LeftLight,
    RightLight,
    PanelLight,
    ABXYLight,
    BAYXLight
} SAPJoyUniLightName;
/**
 * @brief DPad类型
 * @details
 * - EightWay:8向
 * - FourWay:4向
 */
typedef enum GS_ENUM_PACKED {
    EightWay = 0,
    FourWay
} SAPJoyUniDPadType;
/**
 * @brief DPad交换模式
 * @details
 * - SwapOff:默认
 * - SwapDpad2LeftStick:DPad映射到左摇杆
 * - SwapDpad2RightStick:DPad映射到右摇杆
 * - SwapLeftStick2RightStick:左摇杆映射到右摇杆
 */
typedef enum GS_ENUM_PACKED {
    SwapOff = 0,
    SwapDpad2LeftStick,
    SwapDpad2RightStick,
    SwapLeftStick2RightStick
} SAPJoyUniDPadSwapMode;
/**
 * @brief 通知类型
 * @details
 * - GamepadStateNotify:手柄状态通知
 * - GamepadDataSyncNotify:手柄数据同步通知
 */
typedef enum GS_ENUM_PACKED {
    GamepadStateNotify = 0,
    GamepadDataSyncNotify
} SAPJoyUniNotifyType;



/**
 * @brief 描述灯光颜色的结构体
*/
typedef struct
{
    unsigned char r;                    ///< 红
    unsigned char g;                    ///< 绿
    unsigned char b;                    ///< 蓝
} SAPJOY_LIGHTCOLOR;

/**
 * @brief 描述坐标点的结构体
*/
typedef struct
{
    unsigned char x;
    unsigned char y;
} SAPJOY_POINT;

/**
 * @brief 描述灯光颜色的结构体（HSV）
 */
typedef struct
{
    unsigned short h; ///< 色相
    unsigned char s;  ///< 饱和度
    unsigned char v;  ///< 亮度
} SAPJOY_LIGHTCOLOR_HSV;

/**
 * @brief 描述设备版本的结构体
 */
typedef struct
{
    unsigned char engineer[3];
    unsigned char protocol[3];
    unsigned char firmware[4];
    unsigned char hardware[3];
} SAPJOY_VERSION;

/**
 * @brief 描述MAC地址的结构体
 */
typedef struct
{
    unsigned char address[6];
} SAPJOY_MAC;

/**
 * @brief 描述手柄状态的结构体
 */
typedef struct
{
    unsigned char analog_ls_x;
    unsigned char analog_ls_y;
    unsigned char analog_rs_x;
    unsigned char analog_rs_y;

    unsigned char analog_lt;
    unsigned char analog_rt;

    unsigned char b : 1;
    unsigned char a : 1;
    unsigned char y : 1;
    unsigned char x : 1;
    unsigned char l1 : 1;
    unsigned char l2 : 1;
    unsigned char l3 : 1;
    unsigned char r1 : 1;

    unsigned char r2 : 1;
    unsigned char r3 : 1;
    unsigned char minus : 1;
    unsigned char plus : 1;
    unsigned char left : 1;
    unsigned char right : 1;
    unsigned char up : 1;
    unsigned char down : 1;

    unsigned char homw : 1;
    unsigned char vib : 1;
    unsigned char mode : 1;
    unsigned char reserved1 : 5;

    unsigned char m1 : 1;
    unsigned char m2 : 1;
    unsigned char m3 : 1;
    unsigned char m4 : 1;
    unsigned char m5 : 1;
    unsigned char m6 : 1;
    unsigned char m7 : 1;
    unsigned char m8 : 1;

    unsigned char m9 : 1;
    unsigned char reserved2 : 5;
    unsigned char s_xb : 1;
    unsigned char s_ns : 1;

    unsigned char accelerate_x_high;
    unsigned char accelerate_x_low;
    unsigned char accelerate_y_high;
    unsigned char accelerate_y_low;
    unsigned char accelerate_z_high;
    unsigned char accelerate_z_low;

    unsigned char gyro_x_high;
    unsigned char gyro_x_low;
    unsigned char gyro_y_high;
    unsigned char gyro_y_low;
    unsigned char gyro_z_high;
    unsigned char gyro_z_low;

    unsigned char rgb[15];
} SAPJOYUNI_GAMEPADSTATE;

/**
 * @brief 描述数据同步上报的结构体
 */
typedef struct
{
    /*
     * type:同步类型
     *   bit0:宏
     *   bit1:摇杆
     *   bit2:扳机
     *   bit3:体感
     *   bit4:按键
     *   bit5:震动
     *   bit6:RGB
     *   bit7:其他
     */
    unsigned char type;
    SAPJoyUniKey macroKey;
} SAPJOYUNI_DATASYNC;

/**
 * @brief 描述宏步骤的结构体
   @details
   - key:按键
   - index:步骤序号
   - trigger:触发模式
   - loop:循环模式
   - loopTimeIn10MSHigh:循环时间(秒)
   - loopTimeIn10MSLow:循环时间(秒)
   - mappingType:映射类型
   - gamepadKeyCount:手柄按键个数
   - SAPJoyUniMacroMappingCode:映射内容
     可映射为键盘按键、多媒体按键、鼠标以及最多4个手柄按键（4选其1）
*/
typedef struct
{
    SAPJoyUniKey key;
    SAPJoyUniMacroIndex index;
    SAPJoyUniTriggerMode trigger;
    SAPJoyUniMacroLoop loop;
    unsigned char loopTimeIn10MSHigh; // <= 1s
    unsigned char loopTimeIn10MSLow;
    SAPJoyUniMacroMappingType mappingType;
    unsigned char gamepadKeyCount;

    union SAPJoyUniMacroMappingCode
    {
        struct Keyboard
        {
            unsigned char funcKey;
            unsigned char nonFuncKeys[3];
        } keyboard;

        struct Mice
        {
            unsigned char reserved[2];
            unsigned char scroll;
            unsigned char button;
        } mice;

        struct Joystick
        {
            SAPJoyUniKey key[4];
        } joystick;

        struct Media
        {
            unsigned char reserved[2];
            unsigned char key1;
            unsigned char key2;
        } media;

        unsigned int value;
    } mappingCode;

    unsigned char startTimeIn10MSHigh; // <= 60s
    unsigned char startTimeIn10MSLow;
    unsigned char endTimeIn10MSHigh; // <= 60s
    unsigned char endTimeIn10MSLow;
} SAPJOYUNI_MACROSTEP;

/**
 * @brief 描述摇杆曲线的结构体
 */
typedef struct
{
    SAPJoyUniStick stick;
    SAPJoyUniPage page;
    SAPJoyUniKey key;
    SAPJoyUniTriggerMode trigger;
    SAPJOY_LIGHTCOLOR color;
    unsigned char type;
    unsigned char ratio;
    SAPJOY_POINT points[5];
    unsigned char curveType;
    unsigned char curvature;
} SAPJOYUNI_STICKCURVE;

typedef struct
{
    SAPJoyUniStick stick;
    SAPJoyUniPage page;
    SAPJoyUniKey key;
    SAPJoyUniTriggerMode trigger;
    SAPJOY_LIGHTCOLOR_HSV color;
    unsigned char type;
    unsigned char ratio;
    SAPJOY_POINT points[5];
    unsigned char curveType;
    unsigned char curvature;
} SAPJOYUNI_STICKCURVE_HSV;

/**
 * @brief 描述摇杆映射的结构体
 */
typedef struct
{
    SAPJoyUniStick stick;
    unsigned char angle;
    unsigned char innerTriggerRange;
    unsigned char outerTriggerRange;
    SAPJoyUniDirection stickDirectionX;
    SAPJoyUniDirection stickDirectionY;
    unsigned char mode;
    unsigned char state;
    unsigned char miceSensitivityX;
    unsigned char miceSensitivityY;
    SAPJoyUniDirection miceDirectionX;
    SAPJoyUniDirection miceDirectionY;
} SAPJOYUNI_STICKMAPPING;

/**
 * @brief 描述扳机的结构体
 */
typedef struct
{
    SAPJoyUniTrigger trigger;
    SAPJoyUniTriggerType type;
    unsigned char triggerValue;
    unsigned char releaseValue;
    SAPJOY_POINT points[5];
    unsigned char curveType;
    unsigned char curvature;
} SAPJOYUNI_TRIGGERPARAM;

/**
 * @brief 描述体感曲线的结构体
 */
typedef struct
{
    SAPJoyUniPage page;
    SAPJoyUniKey key;
    SAPJoyUniTriggerMode trigger;
    SAPJOY_LIGHTCOLOR color;
    unsigned char ratio;
    SAPJOY_POINT points[5];
    unsigned char curveType;
    unsigned char curvature;
} SAPJOYUNI_MOTIONSENSECURVE;

typedef struct
{
    SAPJoyUniPage page;
    SAPJoyUniKey key;
    SAPJoyUniTriggerMode trigger;
    SAPJOY_LIGHTCOLOR_HSV color;
    unsigned char ratio;
    SAPJOY_POINT points[5];
    unsigned char curveType;
    unsigned char curvature;
} SAPJOYUNI_MOTIONSENSECURVE_HSV;

/**
 * @brief 描述体感映射的结构体
 */
typedef struct
{
    unsigned char angle;
    unsigned char outputTriggerRange;
    SAPJoyUniMotionSenseMode mode;
    SAPJoyUniMotionSenseType type;
    SAPJoyUniMotionSenseShootingMode shootingMode;
    SAPJoyUniKey key;
    SAPJoyUniTriggerMode trigger;
    unsigned char stickSensitivityX;
    unsigned char stickSensitivityY;
    SAPJoyUniDirection stickDirectionX;
    SAPJoyUniDirection stickDirectionY;
} SAPJOYUNI_MOTIONSENSEMAPPING;

/**
 * @brief 描述按键映射的结构体
 */
typedef struct
{
    SAPJoyUniPage page;
    SAPJoyUniKey key;
    SAPJoyUniTriggerMode trigger;
    SAPJOY_LIGHTCOLOR color;
    SAPJoyUniKey mappingKey;
    SAPJoyUniToggle toggle;
    SAPJoyUniTurboMode turboMode;
    unsigned char turboTimes;
    SAPJoyUniMacroMappingType mappingType;
    unsigned char gamepadKeyCount;
    union
    {
        struct
        {
            unsigned char funcKey;
            unsigned char nonFuncKeys[3];
        } keyboard;

        struct
        {
            unsigned char reserved[2];
            unsigned char scroll;
            unsigned char button;
        } mice;

        struct
        {
            SAPJoyUniKey key[4];
        } joystick;

        struct
        {
            unsigned char reserved[2];
            unsigned char key1;
            unsigned char key2;
        } media;

        unsigned int value;
    } mappingCode;
} SAPJOYUNI_KEYMAPPING;
/**
 * @brief 描述按键映射的结构体
 */
typedef struct
{
    SAPJoyUniPage page;
    SAPJoyUniKey key;
    SAPJoyUniTriggerMode trigger;
    SAPJOY_LIGHTCOLOR_HSV color;
    SAPJoyUniKey mappingKey;
    SAPJoyUniToggle toggle;
    SAPJoyUniTurboMode turboMode;
    unsigned char turboTimes;
    SAPJoyUniMacroMappingType mappingType;
    unsigned char gamepadKeyCount;
    union
    {
        struct
        {
            unsigned char funcKey;
            unsigned char nonFuncKeys[3];
        } keyboard;

        struct
        {
            unsigned char reserved[2];
            unsigned char scroll;
            unsigned char button;
        } mice;

        struct
        {
            SAPJoyUniKey key[4];
        } joystick;

        struct
        {
            unsigned char reserved[2];
            unsigned char key1;
            unsigned char key2;
        } media;

        unsigned int value;
    } mappingCode;
} SAPJOYUNI_KEYMAPPING_HSV;

/**
 * @brief 描述震动的结构体
 */
typedef struct
{
    unsigned char leftGripLevel;
    unsigned char rightGripLevel;
    SAPJoyUniVibrateMode leftTriggerMode;
    SAPJoyUniVibrateMode rightTriggerMode;
    unsigned char leftTriggerLevel;
    unsigned char rightTriggerLevel;
} SAPJOYUNI_VIBRATEPARAM;

/**
 * @brief 描述灯效果的结构体
 */
typedef struct
{
    unsigned char brightness;
    unsigned char speed;
    SAPJoyUniLightMode mode;
} SAPJOYUNI_LIGHTPARAM;

/**
 * @brief 描述灯颜色的结构体
 */
typedef struct
{
    SAPJoyUniLightName name;
    SAPJOY_LIGHTCOLOR led[4];
} SAPJOYUNI_LIGHTCOLOR;

/**
 * @brief 描述灯颜色的结构体（HSV）
 */
typedef struct
{
    SAPJoyUniLightName name;
    SAPJOY_LIGHTCOLOR_HSV led[4];
} SAPJOYUNI_LIGHTCOLOR_HSV;

/**
 * @brief 描述设备信息的结构体
 */
typedef struct
{
    unsigned char id;
    unsigned char firmware[2];
    unsigned char mac[6];
    unsigned char battery;
    unsigned char type;
} SAPJOYUNI_DEVICEINFO;

/**
 * @brief 描述震动测试的结构体
 */
typedef struct
{
    unsigned char leftGripValue;
    unsigned char rightGripValue;
    unsigned char leftTriggerValue;
    unsigned char rightTriggerValue;
} SAPJOYUNI_VIBRATETEST;

/**
 * @brief 描述灯光颜色测试的结构体
 */
typedef struct
{
    unsigned char enable;
    SAPJOY_LIGHTCOLOR color;
} SAPJOYUNI_LIGHTCOLORTEST;

/**
 * @brief 描述十字键配置的结构体
 */
typedef struct
{
    SAPJoyUniDPadType type;
    SAPJoyUniDPadSwapMode mode;
    unsigned char layout;
    unsigned char smartStartStop;
} SAPJOYUNI_DPADPARAM;

/**
 * @brief 描述设备类型的结构体
 */
typedef struct
{
    unsigned char id;
    unsigned char type;
} SAPJOYUNI_DEVICETYPE;

/**
 * @brief 描述设备通用参数的结构体
 */
typedef struct
{
    unsigned short sleepTimeInMinutes; ///< 休眠时间（分钟）
    unsigned char autoSleepEnabled;    ///< 是否启用自动休眠，0-禁用，1-启用
    unsigned char reserved[6];         ///< 保留字段，用于后续扩展其他设置
} SAPJOYUNI_GAMEPADPARAM;


typedef struct {
    unsigned char commandId;    // 0 - Start, 1 - Save, 2 - Cancel
    unsigned char partBits;     // BIT(0):LeftStick, BIT(1):RightStick,
                                // BIT(2) :LeftTrigger, BIT(3) : RightTrigger,
                                // BIT(4) : MotionSense
} CustomCalibrationCommand;

typedef struct {
    unsigned char status;       // 0 - Idle, 1 - Calibrating
    unsigned char passedBits;   // BIT(0):LeftStick, BIT(1):RightStick,
                                // BIT(2) :LeftTrigger, BIT(3) : RightTrigger,
                                // BIT(4) : MotionSense
} CustomCalibrationStatus;

typedef struct {
    SAPJoyUniKey key;    // 要录制的宏按键
    unsigned char mode;  // 录制模式，0-开始录制，1-结束录制
} RecordMacroParam;

typedef struct {
    SAPJoyUniKey        key;
    SAPJoyUniMacroIndex index;
} MacroStep;


#pragma pack()

// 命令回调函数类型定义
typedef gs3_ret_t (*gs3_cmd_handler_t)(void* load_cfg, void* cmd_data, uint16_t len, 
                                       uint8_t* response, uint16_t* resp_len);

typedef gs3_ret_t (*gs3_cmd_load_t)(void* load_cfg, void* cmd_data, uint16_t len);

typedef gs3_ret_t (*gs3_cmd_save_t)(void* save_cfg, void* cmd_data, uint16_t len);
									   
// 命令处理项
typedef struct {
    uint8_t cmd;
    gs3_cmd_handler_t handler;
	gs3_cmd_load_t 	  load;
	gs3_cmd_save_t 	  save;
    const char* name;
} gs3_cmd_entry_t;


extern uint8_t gs_key_to_hw(uint8_t gs_key);
extern uint8_t hw_key_to_gs(uint8_t hw_key);
extern gs3_ret_t gs_pc3_main(uint8_t* data, uint16_t len);

#endif

#endif 
