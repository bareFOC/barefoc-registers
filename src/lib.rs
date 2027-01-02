#![no_std]
//! Canonical `#![no_std]` 512-byte control-table register map and protocol
//! constants shared across `barefoc-core`, `barefoc-master`, and `bareConfig`.
//!
//! Register offsets at the crate root are `usize` byte indices for firmware
//! `[u8; CONTROL_TABLE_SIZE]` tables; the [`bus`] submodule exposes the same
//! addresses as `u16` wire addresses for host-side master/workbench SDKs.

/// Total byte capacity of the standardized Control Table.
pub const CONTROL_TABLE_SIZE: usize = 512;
/// Alias for [`CONTROL_TABLE_SIZE`].
pub const TABLE_SIZE: usize = CONTROL_TABLE_SIZE;

/// Byte offset marking the boundary between EEPROM and RAM areas.
pub const EEPROM_AREA_SIZE: usize = 224;

/// Byte size of the volatile RAM register area.
pub const RAM_AREA_SIZE: usize = 288;

// ---------------------------------------------------------------------------
// System & Identity (`0x00..0x5F`)
// ---------------------------------------------------------------------------
pub const REG_MODEL_NUMBER: usize = 0x00;
pub const REG_FIRMWARE_VERSION: usize = 0x02;
pub const REG_PROTOCOL_VERSION: usize = 0x03;

// Board Identity & Bootloader Control
// NOTE: `REG_HARDWARE_UID` (12 bytes) moved from `0x04` (which overlapped
// `REG_NODE_ID` at `0x06` and `REG_CMD_*` at `0x0B..=0x0D`) to extended
// non-overlapping space at `0x304..0x310` (backed by the `hardware_uid`
// sidecar array in `ControlTable`).
pub const REG_HARDWARE_UID: usize = 0x304;
pub const REG_NODE_ID: usize = 0x06;
pub const NODE_ID: usize = REG_NODE_ID;
pub const REG_CMD_REBOOT_BOOTLOADER: usize = 0x0B;
pub const CMD_REBOOT_BOOTLOADER_REG: usize = REG_CMD_REBOOT_BOOTLOADER;
pub const REG_CMD_RUN_CALIBRATION: usize = 0x0C;
pub const CMD_RUN_CALIBRATION_REG: usize = REG_CMD_RUN_CALIBRATION;
/// On-demand sensor bus scan trigger (`0x0D`, 1 byte; write [`CMD_SCAN_SENSORS`] to probe).
pub const REG_CMD_SCAN_SENSORS: usize = 0x0D;
/// Alias for [`REG_CMD_SCAN_SENSORS`].
pub const CMD_SCAN_SENSORS_REG: usize = REG_CMD_SCAN_SENSORS;
pub const REG_BOARD_NODE_ID: usize = 0x10;
pub const REG_BOARD_NAME: usize = 0x11;

// Joint Identity Slots (4x)
// NOTE: `REG_JOINT{0..3}_NAME` are legacy 3-byte-only EEPROM slots; writing
// 12..15-byte names directly into `bytes[offset..]` collides with
// `REG_CALIBRATION_VOLTAGE`/`VALID`, `REG_SENSOR0..3_ANGLE_PLANE`,
// `REG_SENSOR0..3_BUS_ADDR`, `REG_KP_VELOCITY`, `REG_SENSOR_READ_MODE..OFFSET_1`,
// and `REG_SENSOR_BUS_FREQ_HZ..TEMPCO`. `ControlTable::joint_name` /
// `set_joint_name` store full 15-byte names in a dedicated sidecar array
// instead so these EEPROM registers are never overwritten.
pub const REG_JOINT0_ADDR: usize = 0x20;
pub const REG_JOINT0_NAME: usize = 0x21;
pub const REG_CALIBRATION_VOLTAGE: usize = 0x24;
pub const CALIBRATION_VOLTAGE: usize = REG_CALIBRATION_VOLTAGE;
/// Calibration valid flag (`u8`: `0=invalid`, `1=valid`). Moved from `0x25`
/// (which collided with byte 1 of `REG_CALIBRATION_VOLTAGE` at `0x24..=0x27`)
/// to free EEPROM byte `0x28`.
pub const REG_CALIBRATION_VALID: usize = 0x28;
pub const CALIBRATION_VALID: usize = REG_CALIBRATION_VALID;
/// Per-slot TMAG5273 CORDIC angle plane (`u8`: `0=XY`, `1=YZ`, `2=XZ`), EEPROM `0x2C..0x2F`.
pub const REG_SENSOR0_ANGLE_PLANE: usize = 0x2C;
pub const REG_SENSOR1_ANGLE_PLANE: usize = 0x2D;
pub const REG_SENSOR2_ANGLE_PLANE: usize = 0x2E;
pub const REG_SENSOR3_ANGLE_PLANE: usize = 0x2F;
pub const REG_JOINT1_ADDR: usize = 0x30;
pub const REG_JOINT1_NAME: usize = 0x31;
/// Per-slot TMAG5273 magnetic measurement range (`u8`: bit0 `Z_RANGE`, bit1 `XY_RANGE`;
/// `0` = Low high-sensitivity, `1` = High wide-range; default `0x03`), EEPROM `0x34..=0x37`.
pub const REG_SENSOR0_MAG_RANGE: usize = 0x34;
pub const REG_SENSOR1_MAG_RANGE: usize = 0x35;
pub const REG_SENSOR2_MAG_RANGE: usize = 0x36;
pub const REG_SENSOR3_MAG_RANGE: usize = 0x37;
/// Per-slot motor disable mode (`u8`: `0` = Coast / Hi-Z, `1` = Brake / slow-decay short-brake),
/// EEPROM `0x38..=0x3B`. Default `0` (Coast).
pub const REG_MOTOR0_DISABLE_MODE: usize = 0x38;
pub const REG_MOTOR1_DISABLE_MODE: usize = 0x39;
pub const REG_MOTOR2_DISABLE_MODE: usize = 0x3A;
pub const REG_MOTOR3_DISABLE_MODE: usize = 0x3B;
/// Motor disable mode value: high-impedance coast (freewheeling).
pub const DISABLE_MODE_COAST: u8 = 0;
/// Motor disable mode value: slow-decay low-side short-brake.
pub const DISABLE_MODE_BRAKE: u8 = 1;
pub const REG_JOINT2_ADDR: usize = 0x40;
pub const REG_JOINT2_NAME: usize = 0x41;
/// Per-slot runtime sensor bus address (7-bit I2C address or SPI CS index), EEPROM `0x44..0x47`.
pub const REG_SENSOR0_BUS_ADDR: usize = 0x44;
pub const REG_SENSOR1_BUS_ADDR: usize = 0x45;
pub const REG_SENSOR2_BUS_ADDR: usize = 0x46;
pub const REG_SENSOR3_BUS_ADDR: usize = 0x47;
pub const REG_KP_VELOCITY: usize = 0x48;
pub const KP_VELOCITY: usize = REG_KP_VELOCITY;
pub const REG_JOINT3_ADDR: usize = 0x50;
pub const REG_JOINT3_NAME: usize = 0x51;

// Runtime Sensor & Bus Configuration (EEPROM Area, persisted via ConfigStorage)
/// Sensor communication bus clock frequency in Hz (`u32`, 4 bytes, EEPROM `0x54..0x57`).
pub const REG_SENSOR_BUS_FREQ_HZ: usize = 0x54;
/// Sensor measurement range selector (`u8`: `0` = Low, `1` = High, EEPROM `0x58`).
pub const REG_SENSOR_RANGE: usize = 0x58;
/// Sensor oversampling / averaging index (`u8`: `0..=5` -> 1x..32x, EEPROM `0x59`).
pub const REG_SENSOR_AVERAGING: usize = 0x59;
/// Sensor frame CRC enable flag (`u8`: `0` = disabled, `1` = enabled, EEPROM `0x5A`).
pub const REG_SENSOR_CRC_ENABLE: usize = 0x5A;
/// Sensor magnetic temperature compensation (`u8`: `0` = None, `1` = NdBFe, `2` = Ceramic, EEPROM `0x5B`).
pub const REG_SENSOR_TEMPCO: usize = 0x5B;
/// Sensor I2C read mode (`u8`: `0` = Standard, `1` = OneByte16Bit, `2` = OneByte8Bit, EEPROM `0x4C`).
pub const REG_SENSOR_READ_MODE: usize = 0x4C;
/// Sensor volatile gain channel (`u8`: `0` = None, `1` = Ch1, `2` = Ch2, EEPROM `0x4D`).
pub const REG_SENSOR_GAIN_CHANNEL: usize = 0x4D;
/// Sensor volatile gain register (`u8`: `0..=255`, EEPROM `0x4E`).
pub const REG_SENSOR_GAIN: usize = 0x4E;
/// Sensor volatile offset 1 (`i8` as `u8`, EEPROM `0x4F`).
pub const REG_SENSOR_OFFSET_1: usize = 0x4F;
/// Sensor volatile offset 2 (`i8` as `u8`, EEPROM `0x3F`).
pub const REG_SENSOR_OFFSET_2: usize = 0x3F;
/// PWM switching frequency in Hz (`u32`, 4 bytes, EEPROM `0x5C..0x5F`, default `24000`).
pub const REG_PWM_FREQUENCY_HZ: usize = 0x5C;

/// Default PWM switching frequency in Hz (`24000`).
pub const DEFAULT_PWM_FREQUENCY_HZ: u32 = 24_000;
/// Minimum allowed runtime PWM switching frequency in Hz (`10000`).
pub const MIN_PWM_FREQUENCY_HZ: u32 = 10_000;
/// Maximum allowed runtime PWM switching frequency in Hz (`100000`).
pub const MAX_PWM_FREQUENCY_HZ: u32 = 100_000;

// ---------------------------------------------------------------------------
// Linear 4-Axis Motor Bank (`0x60..0xDF`, 32 bytes per slot)
// ---------------------------------------------------------------------------
pub const MOTOR_BANK_START: usize = 0x60;
pub const MOTOR_SLOT_SIZE: usize = 32;

pub const REG_MOTOR0_BASE: usize = 0x60;
pub const REG_MOTOR1_BASE: usize = 0x80;
pub const REG_MOTOR2_BASE: usize = 0xA0;
pub const REG_MOTOR3_BASE: usize = 0xC0;

// Motor 0 convenience aliases
pub const REG_MOTOR0_POLE_PAIRS: usize = REG_MOTOR0_BASE;
pub const REG_MOTOR0_PHASE_RESISTANCE: usize = REG_MOTOR0_BASE + 0x02;
pub const REG_MOTOR0_PHASE_INDUCTANCE: usize = REG_MOTOR0_BASE + 0x06;
pub const REG_MOTOR0_KV_RATING: usize = REG_MOTOR0_BASE + 0x0A;
pub const REG_MOTOR0_ZERO_ELECTRIC_ANGLE: usize = REG_MOTOR0_BASE + 0x0E;
pub const REG_MOTOR0_SENSOR_DIRECTION: usize = REG_MOTOR0_BASE + 0x12;
pub const REG_MOTOR0_SENSOR_TYPE: usize = REG_MOTOR0_BASE + 0x13;
pub const REG_MOTOR0_VOLTAGE_ALIGN: usize = REG_MOTOR0_BASE + 0x14;
pub const REG_MOTOR0_HOMING_OFFSET: usize = REG_MOTOR0_BASE + 0x18;
pub const REG_MOTOR0_CURRENT_OFFSET_A: usize = REG_MOTOR0_BASE + 0x1C;

// Per-motor register offset constants (relative to motor slot base)
#[allow(non_upper_case_globals)]
pub const REG_MOTORx_POLE_PAIRS: usize = 0x00;
#[allow(non_upper_case_globals)]
pub const REG_MOTORx_PHASE_RESISTANCE: usize = 0x02;
#[allow(non_upper_case_globals)]
pub const REG_MOTORx_PHASE_INDUCTANCE: usize = 0x06;
#[allow(non_upper_case_globals)]
pub const REG_MOTORx_KV_RATING: usize = 0x0A;
#[allow(non_upper_case_globals)]
pub const REG_MOTORx_ZERO_ELECTRIC_ANGLE: usize = 0x0E;
#[allow(non_upper_case_globals)]
pub const REG_MOTORx_SENSOR_DIRECTION: usize = 0x12;
#[allow(non_upper_case_globals)]
pub const REG_MOTORx_SENSOR_TYPE: usize = 0x13;
#[allow(non_upper_case_globals)]
pub const REG_MOTORx_VOLTAGE_ALIGN: usize = 0x14;
#[allow(non_upper_case_globals)]
pub const REG_MOTORx_HOMING_OFFSET: usize = 0x18;
#[allow(non_upper_case_globals)]
pub const REG_MOTORx_CURRENT_OFFSET_A: usize = 0x1C;
// Phase B current offsets live outside the full 32-byte motor slot
// (`0x00..0x20`) in dedicated extended non-overlapping space (`0x310..0x320`,
// 4 × f32), backed by the `motor_current_offset_b` sidecar array in `ControlTable`.
pub const REG_MOTOR_CURRENT_OFFSET_B_BASE: usize = 0x310;
pub const REG_MOTOR0_CURRENT_OFFSET_B: usize = REG_MOTOR_CURRENT_OFFSET_B_BASE;
pub const REG_MOTOR1_CURRENT_OFFSET_B: usize = REG_MOTOR_CURRENT_OFFSET_B_BASE + 0x04;
pub const REG_MOTOR2_CURRENT_OFFSET_B: usize = REG_MOTOR_CURRENT_OFFSET_B_BASE + 0x08;
pub const REG_MOTOR3_CURRENT_OFFSET_B: usize = REG_MOTOR_CURRENT_OFFSET_B_BASE + 0x0C;

/// Return the extended register offset for motor slot `slot` (`0..4`) phase B current offset.
#[inline]
pub const fn reg_motor_current_offset_b(slot: usize) -> Option<usize> {
    match slot {
        0..=3 => Some(REG_MOTOR_CURRENT_OFFSET_B_BASE + slot * 4),
        _ => None,
    }
}

// Numerical values for REG_MOTORx_SENSOR_TYPE / REG_SENSORx_TYPE
pub const SENSOR_TYPE_NONE: u8 = 0;
pub const SENSOR_TYPE_DEFAULT: u8 = SENSOR_TYPE_NONE;
pub const SENSOR_TYPE_VIRTUAL: u8 = 1;
pub const SENSOR_TYPE_TMAG5273: u8 = 2;
pub const SENSOR_TYPE_AS5600: u8 = 3;
pub const SENSOR_TYPE_AS5048B: u8 = 4;
pub const SENSOR_TYPE_MT6701: u8 = 5;
pub const SENSOR_TYPE_AS5047P: u8 = 6;
pub const SENSOR_TYPE_AS5048A: u8 = 7;
pub const SENSOR_TYPE_MA730: u8 = 8;
pub const SENSOR_TYPE_GENERIC_SSI: u8 = 9;
pub const SENSOR_TYPE_QEI: u8 = 10;
pub const SENSOR_TYPE_HALL: u8 = 11;
pub const SENSOR_TYPE_SENSORLESS_BEMF: u8 = 12;
pub const SENSOR_TYPE_SENSORLESS_ORTEGA: u8 = 13;
pub const SENSOR_TYPE_SENSORLESS_HFI: u8 = 14;

/// Physical transport / interface class for a [`SensorType`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensorTransport {
    /// No physical sensor (`SensorType::None`).
    None,
    /// Software/virtual dummy sensor (`SensorType::Virtual`).
    Virtual,
    /// I2C / I3C bus sensor.
    I2c,
    /// Standard 4-wire SPI sensor.
    Spi,
    /// Synchronous Serial Interface (2/3-wire SSI over SPI).
    Ssi,
    /// Hardware timer Quadrature Encoder Interface (ABZ pins).
    Qei,
    /// 3-phase Hall-effect GPIO inputs.
    Hall,
    /// Sensorless Back-EMF (BEMF) ADC divider sensing.
    SensorlessBemf,
    /// Sensorless sinusoidal FOC (`OrtegaFluxFoc` / `HybridHfiFoc`) via low-side CSA ADC.
    SensorlessFoc,
}

impl SensorTransport {
    /// Returns `true` if this transport requires a declared communication bus.
    pub const fn requires_bus(self) -> bool {
        matches!(self, Self::I2c | Self::Spi | Self::Ssi)
    }

    /// Returns `true` if this transport is pin-based (QEI / Hall) and must not specify `bus:`.
    pub const fn is_pin_only(self) -> bool {
        matches!(self, Self::Qei | Self::Hall)
    }

    /// Returns `true` if this transport is compatible with a `[communication <bus>]` `protocol`.
    pub fn matches_bus_protocol(self, protocol: &str) -> bool {
        if protocol.eq_ignore_ascii_case("i2c") || protocol.eq_ignore_ascii_case("i3c") {
            matches!(self, Self::I2c)
        } else if protocol.eq_ignore_ascii_case("spi") {
            matches!(self, Self::Spi | Self::Ssi)
        } else {
            false
        }
    }
}

/// Per-slot runtime sensor type aliases into each motor bank (`0x73`, `0x93`, `0xB3`, `0xD3`).
pub const REG_SENSOR0_TYPE: usize = REG_MOTOR0_BASE + REG_MOTORx_SENSOR_TYPE;
pub const REG_SENSOR1_TYPE: usize = REG_MOTOR1_BASE + REG_MOTORx_SENSOR_TYPE;
pub const REG_SENSOR2_TYPE: usize = REG_MOTOR2_BASE + REG_MOTORx_SENSOR_TYPE;
pub const REG_SENSOR3_TYPE: usize = REG_MOTOR3_BASE + REG_MOTORx_SENSOR_TYPE;

/// Canonical runtime sensor driver type stored per slot in EEPROM.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum SensorType {
    /// No sensor / auto-detect fallback.
    #[default]
    None = SENSOR_TYPE_NONE,
    /// Virtual dummy sensor for open-loop diagnostics.
    Virtual = SENSOR_TYPE_VIRTUAL,
    /// TI TMAG5273 3D Hall-effect sensor (I2C).
    Tmag5273 = SENSOR_TYPE_TMAG5273,
    /// ams AS5600 12-bit magnetic encoder (I2C).
    As5600 = SENSOR_TYPE_AS5600,
    /// ams AS5048B 14-bit magnetic encoder (I2C).
    As5048b = SENSOR_TYPE_AS5048B,
    /// MagnTek MT6701 14-bit magnetic encoder (SPI/SSI).
    Mt6701 = SENSOR_TYPE_MT6701,
    /// ams AS5047P 14-bit magnetic encoder (SPI).
    As5047p = SENSOR_TYPE_AS5047P,
    /// ams AS5048A 14-bit magnetic encoder (SPI).
    As5048a = SENSOR_TYPE_AS5048A,
    /// MPS MA730 14-bit magnetic encoder (SPI).
    Ma730 = SENSOR_TYPE_MA730,
    /// Generic binary/Gray-code SSI encoder (SPI/SSI).
    GenericSsi = SENSOR_TYPE_GENERIC_SSI,
    /// Quadrature Encoder Interface via hardware timer (ABZ pins).
    Qei = SENSOR_TYPE_QEI,
    /// 3-phase Hall-effect sensors (GPIO pins).
    Hall = SENSOR_TYPE_HALL,
    /// Sensorless 6-step BEMF zero-crossing + sine slow-start.
    SensorlessBemf = SENSOR_TYPE_SENSORLESS_BEMF,
    /// Sensorless sinusoidal FOC via Active-Flux Ortega observer (Option B1).
    SensorlessOrtega = SENSOR_TYPE_SENSORLESS_ORTEGA,
    /// Sensorless sinusoidal FOC via V0-synced HFI + Ortega handover (Option B2).
    SensorlessHfi = SENSOR_TYPE_SENSORLESS_HFI,
}

impl SensorType {
    /// All canonical [`SensorType`] variants in ascending discriminant order.
    pub const ALL: &'static [SensorType] = &[
        Self::None,
        Self::Virtual,
        Self::Tmag5273,
        Self::As5600,
        Self::As5048b,
        Self::Mt6701,
        Self::As5047p,
        Self::As5048a,
        Self::Ma730,
        Self::GenericSsi,
        Self::Qei,
        Self::Hall,
        Self::SensorlessBemf,
        Self::SensorlessOrtega,
        Self::SensorlessHfi,
    ];

    /// Capability bitmask bit (`1 << (self as u8)`) for `Sensor{i}SupportedMask`.
    #[inline]
    pub const fn bit(self) -> u16 {
        1u16 << (self as u8)
    }

    /// Physical transport class for this sensor type.
    #[inline]
    pub const fn transport(self) -> SensorTransport {
        match self {
            Self::None => SensorTransport::None,
            Self::Virtual => SensorTransport::Virtual,
            Self::Tmag5273 | Self::As5600 | Self::As5048b => SensorTransport::I2c,
            Self::Mt6701 | Self::GenericSsi => SensorTransport::Ssi,
            Self::As5047p | Self::As5048a | Self::Ma730 => SensorTransport::Spi,
            Self::Qei => SensorTransport::Qei,
            Self::Hall => SensorTransport::Hall,
            Self::SensorlessBemf => SensorTransport::SensorlessBemf,
            Self::SensorlessOrtega | Self::SensorlessHfi => SensorTransport::SensorlessFoc,
        }
    }

    /// Default capability bitmask for all sensors matching `bus_protocol` (`"i2c"` / `"i3c"` / `"spi"`).
    /// Always includes `None` (0) and `Virtual` (1) only? No: only sensors of that bus transport
    /// (plus `None` so a slot can be cleared).
    pub fn default_mask_for_protocol(bus_protocol: &str) -> u16 {
        let mut mask = 0u16;
        let mut i = 0usize;
        while i < Self::ALL.len() {
            let ty = Self::ALL[i];
            if ty.transport().matches_bus_protocol(bus_protocol) {
                mask |= ty.bit();
            }
            i += 1;
        }
        mask
    }

    /// Canonical lowercase INI identifier string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Virtual => "virtual",
            Self::Tmag5273 => "tmag5273",
            Self::As5600 => "as5600",
            Self::As5048b => "as5048b",
            Self::Mt6701 => "mt6701",
            Self::As5047p => "as5047p",
            Self::As5048a => "as5048a",
            Self::Ma730 => "ma730",
            Self::GenericSsi => "generic_ssi",
            Self::Qei => "qei",
            Self::Hall => "hall",
            Self::SensorlessBemf => "sensorless_bemf",
            Self::SensorlessOrtega => "sensorless_ortega",
            Self::SensorlessHfi => "sensorless_hfi",
        }
    }

    /// Parse from a case-insensitive INI/CLI string.
    pub fn from_str_name(s: &str) -> Option<Self> {
        let t = s.trim();
        if t.eq_ignore_ascii_case("none")
            || t.eq_ignore_ascii_case("auto")
            || t.eq_ignore_ascii_case("default")
            || t.eq_ignore_ascii_case("default_onboard")
            || t.eq_ignore_ascii_case("onboard")
        {
            Some(Self::None)
        } else if t.eq_ignore_ascii_case("virtual") {
            Some(Self::Virtual)
        } else if t.eq_ignore_ascii_case("tmag5273") {
            Some(Self::Tmag5273)
        } else if t.eq_ignore_ascii_case("as5600") {
            Some(Self::As5600)
        } else if t.eq_ignore_ascii_case("as5048b") {
            Some(Self::As5048b)
        } else if t.eq_ignore_ascii_case("mt6701") || t.eq_ignore_ascii_case("mt6701_ssi") {
            Some(Self::Mt6701)
        } else if t.eq_ignore_ascii_case("as5047p") {
            Some(Self::As5047p)
        } else if t.eq_ignore_ascii_case("as5048a") {
            Some(Self::As5048a)
        } else if t.eq_ignore_ascii_case("ma730") {
            Some(Self::Ma730)
        } else if t.eq_ignore_ascii_case("generic_ssi") || t.eq_ignore_ascii_case("generic-ssi") {
            Some(Self::GenericSsi)
        } else if t.eq_ignore_ascii_case("qei")
            || t.eq_ignore_ascii_case("encoder_qei")
            || t.eq_ignore_ascii_case("encoder")
            || t.eq_ignore_ascii_case("abz")
        {
            Some(Self::Qei)
        } else if t.eq_ignore_ascii_case("hall") {
            Some(Self::Hall)
        } else if t.eq_ignore_ascii_case("sensorless_bemf")
            || t.eq_ignore_ascii_case("sensorless-bemf")
            || t.eq_ignore_ascii_case("bemf")
        {
            Some(Self::SensorlessBemf)
        } else if t.eq_ignore_ascii_case("sensorless_ortega")
            || t.eq_ignore_ascii_case("sensorless-ortega")
            || t.eq_ignore_ascii_case("ortega")
        {
            Some(Self::SensorlessOrtega)
        } else if t.eq_ignore_ascii_case("sensorless_hfi")
            || t.eq_ignore_ascii_case("sensorless-hfi")
            || t.eq_ignore_ascii_case("hfi")
        {
            Some(Self::SensorlessHfi)
        } else {
            None
        }
    }
}

impl TryFrom<u8> for SensorType {
    type Error = u8;

    fn try_from(val: u8) -> Result<Self, Self::Error> {
        match val {
            SENSOR_TYPE_NONE => Ok(Self::None),
            SENSOR_TYPE_VIRTUAL => Ok(Self::Virtual),
            SENSOR_TYPE_TMAG5273 => Ok(Self::Tmag5273),
            SENSOR_TYPE_AS5600 => Ok(Self::As5600),
            SENSOR_TYPE_AS5048B => Ok(Self::As5048b),
            SENSOR_TYPE_MT6701 => Ok(Self::Mt6701),
            SENSOR_TYPE_AS5047P => Ok(Self::As5047p),
            SENSOR_TYPE_AS5048A => Ok(Self::As5048a),
            SENSOR_TYPE_MA730 => Ok(Self::Ma730),
            SENSOR_TYPE_GENERIC_SSI => Ok(Self::GenericSsi),
            SENSOR_TYPE_QEI => Ok(Self::Qei),
            SENSOR_TYPE_HALL => Ok(Self::Hall),
            SENSOR_TYPE_SENSORLESS_BEMF => Ok(Self::SensorlessBemf),
            SENSOR_TYPE_SENSORLESS_ORTEGA => Ok(Self::SensorlessOrtega),
            SENSOR_TYPE_SENSORLESS_HFI => Ok(Self::SensorlessHfi),
            other => Err(other),
        }
    }
}

/// Return the EEPROM byte offset for sensor slot `slot` (`0..4`) `SensorType`.
pub const fn reg_sensor_type(slot: usize) -> Option<usize> {
    match slot {
        0 => Some(REG_SENSOR0_TYPE),
        1 => Some(REG_SENSOR1_TYPE),
        2 => Some(REG_SENSOR2_TYPE),
        3 => Some(REG_SENSOR3_TYPE),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Runtime motor type & driver capability (runtime-motor-type-and-driver-presets)
// ---------------------------------------------------------------------------
//
// `Motor{i}Type` occupies previously-reserved singleton bytes — no existing
// register is renumbered (same allocation discipline as
// `REG_CMD_APPLY_CONFIG`/`REG_CONFIG_GENERATION`):
//   - `Motor0Type`/`Motor1Type`: command-block alignment padding `0x12E..0x12F`
//   - `Motor2Type`/`Motor3Type`: reserved RAM tail `0x1D5..0x1D7` (0x1D7 stays
//     reserved; `0x1D8` is `REG_HARDWARE_ERROR_STATUS_EXT`)
/// Runtime motor type for slot 0 (`0x12E`, formerly command-block padding).
pub const REG_MOTOR0_TYPE: usize = 0x12E;
/// Runtime motor type for slot 1 (`0x12F`, formerly command-block padding).
pub const REG_MOTOR1_TYPE: usize = 0x12F;
/// Runtime motor type for slot 2 (`0x1D5`, formerly reserved tail).
pub const REG_MOTOR2_TYPE: usize = 0x1D5;
/// Runtime motor type for slot 3 (`0x1D6`, formerly reserved tail).
pub const REG_MOTOR3_TYPE: usize = 0x1D6;

/// Numerical value for [`MotorType::None`] in `Motor{i}Type`.
pub const MOTOR_TYPE_NONE: u8 = 0;
/// Numerical value for [`MotorType::Bldc`] in `Motor{i}Type`.
pub const MOTOR_TYPE_BLDC: u8 = 1;
/// Numerical value for [`MotorType::Dc`] in `Motor{i}Type`.
pub const MOTOR_TYPE_DC: u8 = 2;
/// Numerical value for [`MotorType::Stepper`] in `Motor{i}Type`.
pub const MOTOR_TYPE_STEPPER: u8 = 3;

/// Half-bridge claims per [`MotorType`]: BLDC needs 3 half-bridges, a
/// center-aligned DC H-bridge 2, a 2-phase stepper 4, `None` claims none.
pub const MOTOR_TYPE_HALF_BRIDGE_CLAIM: [u8; 4] = [0, 3, 2, 4];

/// Return the byte offset for motor slot `slot` (`0..4`) `Motor{i}Type`.
pub const fn reg_motor_type(slot: usize) -> Option<usize> {
    match slot {
        0 => Some(REG_MOTOR0_TYPE),
        1 => Some(REG_MOTOR1_TYPE),
        2 => Some(REG_MOTOR2_TYPE),
        3 => Some(REG_MOTOR3_TYPE),
        _ => None,
    }
}

/// Runtime-selectable motor topology stored per slot in `Motor{i}Type`.
///
/// The capable set for a driver slot is published in
/// `Driver{i}CapableMotorMask` (bit `1 << MotorType as u8`, bit 15 =
/// [`MOTOR_MASK_LOCKED_BIT`] when the driver is compile-time locked).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum MotorType {
    /// No motor / channel disabled (claims 0 half-bridges).
    #[default]
    None = MOTOR_TYPE_NONE,
    /// 3-phase BLDC over 3 half-bridges (SVPWM / sine modulation).
    Bldc = MOTOR_TYPE_BLDC,
    /// DC motor over 2 half-bridges as a center-aligned H-bridge.
    Dc = MOTOR_TYPE_DC,
    /// 2-phase stepper over 4 half-bridges (or indexed STEP/DIR silicon).
    Stepper = MOTOR_TYPE_STEPPER,
}

impl MotorType {
    /// All canonical [`MotorType`] variants in ascending discriminant order.
    pub const ALL: &'static [MotorType] =
        &[Self::None, Self::Bldc, Self::Dc, Self::Stepper];

    /// Capability bitmask bit (`1 << (self as u8)`) for `Driver{i}CapableMotorMask`.
    #[inline]
    pub const fn bit(self) -> u16 {
        1u16 << (self as u8)
    }

    /// Half-bridges claimed on a half-bridge stage (indexed STEP/DIR drivers
    /// report `0` at the BSP preset layer; see `bare-bsp` driver presets).
    #[inline]
    pub const fn half_bridge_claim(self) -> u8 {
        MOTOR_TYPE_HALF_BRIDGE_CLAIM[self as usize]
    }

    /// Resolve the default [`MotorType`] for a driver slot from its BSP topology
    /// string and capability mask (falling back in BLDC -> DC -> Stepper order).
    pub fn default_for_topology(topology: &str, capable_motor_mask: u16) -> Self {
        let preferred = if topology.eq_ignore_ascii_case("stepper") {
            Self::Stepper
        } else if topology.eq_ignore_ascii_case("h_bridge") {
            Self::Dc
        } else {
            Self::Bldc
        };
        if capable_motor_mask & preferred.bit() != 0 {
            return preferred;
        }
        for ty in [Self::Bldc, Self::Dc, Self::Stepper] {
            if capable_motor_mask & ty.bit() != 0 {
                return ty;
            }
        }
        Self::None
    }

    /// Canonical lowercase INI identifier string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Bldc => "bldc",
            Self::Dc => "dc",
            Self::Stepper => "stepper",
        }
    }

    /// Parse from a case-insensitive INI/CLI string (`none`, `bldc`, `dc`,
    /// `stepper`; `BLDC`/`DC` acronyms preserved upstream-style).
    pub fn from_str_name(s: &str) -> Option<Self> {
        let t = s.trim();
        if t.eq_ignore_ascii_case("none") || t.eq_ignore_ascii_case("off") {
            Some(Self::None)
        } else if t.eq_ignore_ascii_case("bldc") {
            Some(Self::Bldc)
        } else if t.eq_ignore_ascii_case("dc") {
            Some(Self::Dc)
        } else if t.eq_ignore_ascii_case("stepper") {
            Some(Self::Stepper)
        } else {
            None
        }
    }
}

impl TryFrom<u8> for MotorType {
    type Error = u8;

    fn try_from(val: u8) -> Result<Self, Self::Error> {
        match val {
            MOTOR_TYPE_NONE => Ok(Self::None),
            MOTOR_TYPE_BLDC => Ok(Self::Bldc),
            MOTOR_TYPE_DC => Ok(Self::Dc),
            MOTOR_TYPE_STEPPER => Ok(Self::Stepper),
            other => Err(other),
        }
    }
}

/// Bit 15 of `Driver{i}CapableMotorMask` (`0x8000`): set when the driver slot
/// is locked (`runtime_configurable == false`, e.g. dedicated STEP/DIR
/// silicon or a fixed `generic_hbridge`), mirroring [`SENSOR_MASK_LOCKED_BIT`].
pub const MOTOR_MASK_LOCKED_BIT: u16 = 0x8000;

/// Per-slot read-only `u16` capable-motor mask + lock bit (extended MultiBus
/// space beyond the 512-byte table, mirroring `Sensor{i}SupportedMask` at
/// `0x230..`; firmware seeds the value from the BSP driver preset).
pub const REG_DRIVER0_CAPABLE_MOTOR_MASK: usize = 0x250;
/// Per-slot read-only `u16` capable-motor mask + lock bit for driver slot 1.
pub const REG_DRIVER1_CAPABLE_MOTOR_MASK: usize = 0x254;
/// Per-slot read-only `u16` capable-motor mask + lock bit for driver slot 2.
pub const REG_DRIVER2_CAPABLE_MOTOR_MASK: usize = 0x258;
/// Per-slot read-only `u16` capable-motor mask + lock bit for driver slot 3.
pub const REG_DRIVER3_CAPABLE_MOTOR_MASK: usize = 0x25C;

/// Per-slot read-only half-bridge count (`u8`; `0` = indexed STEP/DIR silicon
/// with no half-bridge stage, extended MultiBus space as above).
pub const REG_DRIVER0_HALF_BRIDGE_COUNT: usize = 0x260;
/// Per-slot read-only half-bridge count for driver slot 1.
pub const REG_DRIVER1_HALF_BRIDGE_COUNT: usize = 0x261;
/// Per-slot read-only half-bridge count for driver slot 2.
pub const REG_DRIVER2_HALF_BRIDGE_COUNT: usize = 0x262;
/// Per-slot read-only half-bridge count for driver slot 3.
pub const REG_DRIVER3_HALF_BRIDGE_COUNT: usize = 0x263;

/// Return the MultiBus register offset for `Driver{slot}CapableMotorMask` (`0..4`).
#[inline]
pub const fn reg_driver_capable_motor_mask(slot: usize) -> Option<usize> {
    match slot {
        0 => Some(REG_DRIVER0_CAPABLE_MOTOR_MASK),
        1 => Some(REG_DRIVER1_CAPABLE_MOTOR_MASK),
        2 => Some(REG_DRIVER2_CAPABLE_MOTOR_MASK),
        3 => Some(REG_DRIVER3_CAPABLE_MOTOR_MASK),
        _ => None,
    }
}

/// Return the MultiBus register offset for `Driver{slot}HalfBridgeCount` (`0..4`).
#[inline]
pub const fn reg_driver_half_bridge_count(slot: usize) -> Option<usize> {
    match slot {
        0 => Some(REG_DRIVER0_HALF_BRIDGE_COUNT),
        1 => Some(REG_DRIVER1_HALF_BRIDGE_COUNT),
        2 => Some(REG_DRIVER2_HALF_BRIDGE_COUNT),
        3 => Some(REG_DRIVER3_HALF_BRIDGE_COUNT),
        _ => None,
    }
}

/// Encode `(capable_motor_mask, runtime_configurable)` into the wire `u16`
/// format for `Driver{i}CapableMotorMask` (bit 15 = `!runtime_configurable`).
#[inline]
pub const fn encode_driver_capable_motor_mask(
    capable_motor_mask: u16,
    runtime_configurable: bool,
) -> u16 {
    (capable_motor_mask & !MOTOR_MASK_LOCKED_BIT)
        | if runtime_configurable {
            0
        } else {
            MOTOR_MASK_LOCKED_BIT
        }
}

/// Decode a wire `Driver{i}CapableMotorMask` `u16` into
/// `(capable_motor_mask, runtime_configurable)`.
#[inline]
pub const fn decode_driver_capable_motor_mask(raw: u16) -> (u16, bool) {
    (
        raw & !MOTOR_MASK_LOCKED_BIT,
        (raw & MOTOR_MASK_LOCKED_BIT) == 0,
    )
}

// ---------------------------------------------------------------------------
// Per-joint outer controller selection & ADRC tuning
// (add-adrc-kinematics-controller)
// ---------------------------------------------------------------------------
//
// The 512-byte table has no contiguous free span left for per-joint ADRC
// parameters (the motor bank is fully packed and the UID/joint-name fields
// are occupied), so — following the `Driver{i}CapableMotorMask` precedent
// — these registers live in the extended MultiBus space beyond the table,
// immediately after `Driver{i}HalfBridgeCount` (`0x260..0x263`). No existing
// register is renumbered:
//
// - `OuterController{i}Mode` (`u8`): `0x264..0x267` (one byte per joint,
//   packed like the half-bridge counts).
// - Per-joint ADRC gains, 16 bytes per joint at `0x268 + 16·joint`:
//   `AdrcOmegaC` (`f32`, +0x00), `AdrcOmegaO` (`f32`, +0x04), `AdrcB0`
//   (`f32`, +0x08), `AdrcLimit` (`f32`, +0x0C). Joint 3 ends at `0x2A8`.
//
// `ControlTable` mirrors these registers in dedicated per-joint fields
// (like `driver_capable_motor_masks`) and validates them in the
// transactional `CMD_APPLY_CONFIG` path; persistence across reboot is via
// the runtime INI profile (`bare-bsp`), which bareConfig re-applies — the
// same mechanism `Motor{i}Type` (RAM-area bytes) already relies on.

/// First byte of the per-joint `OuterControllerMode` block (`0x264`, u8 ×4).
pub const REG_OUTER_CONTROLLER0_MODE: usize = 0x264;
/// Per-joint outer-controller mode for joint 1 (`0x265`).
pub const REG_OUTER_CONTROLLER1_MODE: usize = 0x265;
/// Per-joint outer-controller mode for joint 2 (`0x266`).
pub const REG_OUTER_CONTROLLER2_MODE: usize = 0x266;
/// Per-joint outer-controller mode for joint 3 (`0x267`).
pub const REG_OUTER_CONTROLLER3_MODE: usize = 0x267;

/// First byte of the per-joint ADRC gain blocks (`0x268`); each joint
/// occupies 16 bytes (`ωc`, `ωo`, `b0`, `limit`, all `f32` LE).
pub const REG_ADRC_JOINT0_BASE: usize = 0x268;
/// Byte stride of one joint's ADRC gain block.
pub const REG_ADRC_JOINT_STRIDE: usize = 16;
/// Exclusive end of the extended ADRC register space (`0x2A8`).
pub const CONTROL_TABLE_ADRC_END: usize = 0x2A8;

// ---------------------------------------------------------------------------
// Raw diagnostic telemetry for the automated HIL harness
// (automated-hil-test-harness)
// ---------------------------------------------------------------------------
//
// Read-only diagnostics published by the firmware runner on every control
// tick. Following the `Driver{i}CapableMotorMask`/ADRC precedent these
// registers live in the extended MultiBus space beyond the 512-byte table,
// immediately after the ADRC block (`0x2A8`). No existing register is
// renumbered (the legacy in-table `REG_LOOP_TIME_US` at `0x1D0` keeps its
// address and is mirrored by `REG_SAMPLE_LOOP_TIME_US`):
//
// - `SampleTimestampUs` (`u32`, `0x2A8`): MCU microsecond timestamp of the
//   latest control-loop sample; enables synchronized
//   `(theta_mot, theta_out, t_us)` capture and jitter measurement.
// - `SampleLoopTimeUs` (`u16`, `0x2AC`): measured execution duration of
//   that tick in microseconds (`0x2AE..0x2B0` reserved padding).
// - `RawSensorAngle` (`f32`, `0x2B0`): uncalibrated raw sensor angle in
//   `[0, 2π)` prior to `zero_angle` / `sensor_dir` transforms (`0.0` when
//   no sensor is fitted/readable).
// - `PhaseCurrentA/B/C` (`f32`, `0x2B4..0x2C0`): measured phase currents
//   in amperes where shunt/mirror sensing is equipped (`f32::NAN` when
//   unequipped; mirror-only backends report the sensed phase in `A` and
//   `0.0` in `B`/`C`).
//
// Telemetry is read-only diagnostic data: it is never staged through the
// transactional `CMD_APPLY_CONFIG` path and does not gate configuration.

/// First byte of the raw HIL diagnostic telemetry block (`0x2A8`).
pub const REG_HIL_TELEMETRY_BASE: usize = CONTROL_TABLE_ADRC_END;
/// Microsecond timestamp of the latest control-loop sample (`u32`, `0x2A8`, RO).
pub const REG_SAMPLE_TIMESTAMP_US: usize = 0x2A8;
/// Measured execution duration of the latest tick (`u16`, `0x2AC`, RO);
/// mirror of the in-table [`REG_LOOP_TIME_US`] for single-burst HIL reads.
pub const REG_SAMPLE_LOOP_TIME_US: usize = 0x2AC;
/// Uncalibrated raw sensor angle in `[0, 2π)` (`f32`, `0x2B0`, RO).
pub const REG_RAW_SENSOR_ANGLE: usize = 0x2B0;
/// Measured phase-A current (`f32`, amperes, `0x2B4`, RO).
pub const REG_PHASE_CURRENT_A: usize = 0x2B4;
/// Measured phase-B current (`f32`, amperes, `0x2B8`, RO).
pub const REG_PHASE_CURRENT_B: usize = 0x2B8;
/// Measured phase-C current (`f32`, amperes, `0x2BC`, RO).
pub const REG_PHASE_CURRENT_C: usize = 0x2BC;
/// Exclusive end of the raw HIL diagnostic telemetry block (`0x2C0`).
pub const REG_HIL_TELEMETRY_END: usize = 0x2C0;
/// Byte length of the raw HIL diagnostic telemetry block.
pub const HIL_TELEMETRY_LEN: usize = REG_HIL_TELEMETRY_END - REG_HIL_TELEMETRY_BASE;
/// Exclusive end of the extended register space (`0x200` table +
/// extended masks/ADRC/HIL/aux/non-overlapping sidecar blocks, `0x340`).
pub const CONTROL_TABLE_EXTENDED_SIZE: usize = 0x340;

/// Numerical value for [`OuterControllerMode::Pid`] in `OuterController{i}Mode`.
pub const OUTER_CONTROLLER_PID: u8 = 0;
/// Numerical value for [`OuterControllerMode::Adrc`] in `OuterController{i}Mode`.
pub const OUTER_CONTROLLER_ADRC: u8 = 1;

/// Per-joint selectable outer-loop controller stored in
/// `OuterController{i}Mode`. `Pid` is the historical default and is
/// behaviour-identical to the pre-ADRC firmware when unused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum OuterControllerMode {
    /// Classic PID outer loop ([`PIDController`] upstream semantics).
    #[default]
    Pid = OUTER_CONTROLLER_PID,
    /// 2nd-order linear ADRC with a 3-state ESO (see `barefoc-core`).
    Adrc = OUTER_CONTROLLER_ADRC,
}

impl OuterControllerMode {
    /// All canonical variants in ascending discriminant order.
    pub const ALL: &'static [OuterControllerMode] = &[Self::Pid, Self::Adrc];

    /// Canonical lowercase INI identifier string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pid => "pid",
            Self::Adrc => "adrc",
        }
    }

    /// Parse from a case-insensitive INI/CLI string (`pid`, `adrc`).
    pub fn from_str_name(s: &str) -> Option<Self> {
        let t = s.trim();
        if t.eq_ignore_ascii_case("pid") {
            Some(Self::Pid)
        } else if t.eq_ignore_ascii_case("adrc") {
            Some(Self::Adrc)
        } else {
            None
        }
    }
}

impl TryFrom<u8> for OuterControllerMode {
    type Error = u8;

    fn try_from(val: u8) -> Result<Self, Self::Error> {
        match val {
            OUTER_CONTROLLER_PID => Ok(Self::Pid),
            OUTER_CONTROLLER_ADRC => Ok(Self::Adrc),
            other => Err(other),
        }
    }
}

/// Return the MultiBus register offset for `OuterController{slot}Mode` (`0..4`).
#[inline]
pub const fn reg_outer_controller_mode(slot: usize) -> Option<usize> {
    match slot {
        0 => Some(REG_OUTER_CONTROLLER0_MODE),
        1 => Some(REG_OUTER_CONTROLLER1_MODE),
        2 => Some(REG_OUTER_CONTROLLER2_MODE),
        3 => Some(REG_OUTER_CONTROLLER3_MODE),
        _ => None,
    }
}

/// Return the base MultiBus register offset of joint `slot`'s ADRC gain
/// block (`0x268 + 16·slot`, `0..4`).
#[inline]
pub const fn reg_adrc_joint_base(slot: usize) -> Option<usize> {
    match slot {
        0..=3 => Some(REG_ADRC_JOINT0_BASE + slot * REG_ADRC_JOINT_STRIDE),
        _ => None,
    }
}

/// Return the `AdrcOmegaC` (`f32`, rad/s) register offset for joint `slot`.
#[inline]
pub const fn reg_adrc_omega_c(slot: usize) -> Option<usize> {
    match reg_adrc_joint_base(slot) {
        Some(base) => Some(base),
        None => None,
    }
}

/// Return the `AdrcOmegaO` (`f32`, rad/s) register offset for joint `slot`.
#[inline]
pub const fn reg_adrc_omega_o(slot: usize) -> Option<usize> {
    match reg_adrc_joint_base(slot) {
        Some(base) => Some(base + 0x04),
        None => None,
    }
}

/// Return the `AdrcB0` (`f32` nominal control gain) register offset for
/// joint `slot`.
#[inline]
pub const fn reg_adrc_b0(slot: usize) -> Option<usize> {
    match reg_adrc_joint_base(slot) {
        Some(base) => Some(base + 0x08),
        None => None,
    }
}

/// Return the `AdrcLimit` (`f32`, symmetric output clamp; `0` = unlimited)
/// register offset for joint `slot`.
#[inline]
pub const fn reg_adrc_limit(slot: usize) -> Option<usize> {
    match reg_adrc_joint_base(slot) {
        Some(base) => Some(base + 0x0C),
        None => None,
    }
}

/// Default ADRC controller bandwidth `ωc` (rad/s).
pub const DEFAULT_ADRC_OMEGA_C: f32 = 15.0;
/// Default ADRC observer bandwidth `ωo` (rad/s). Conservative for a 1 kHz
/// outer loop (`β3 = ωo³` amplifies encoder quantization noise above
/// ~120 rad/s — guidance, not a hard window edge).
pub const DEFAULT_ADRC_OMEGA_O: f32 = 60.0;
/// Default nominal control gain `b0`.
pub const DEFAULT_ADRC_B0: f32 = 1.0;
/// Default symmetric ADRC output limit (command units, `0` = unlimited).
pub const DEFAULT_ADRC_LIMIT: f32 = 50.0;

/// Largest `ωc` accepted by the transactional apply validator (rad/s).
pub const ADRC_OMEGA_C_MAX: f32 = 1000.0;
/// Largest `ωo` accepted by the transactional apply validator (rad/s).
pub const ADRC_OMEGA_O_MAX: f32 = 2000.0;
/// Largest `b0` accepted by the transactional apply validator.
pub const ADRC_B0_MAX: f32 = 1_000_000.0;

/// Transactional validity envelope for one joint's ADRC tuning: all values
/// finite, `ωc ∈ (0, ADRC_OMEGA_C_MAX]`, `ωo ∈ (0, ADRC_OMEGA_O_MAX]`,
/// `b0 ∈ (0, ADRC_B0_MAX]`, and `limit >= 0` (`0` = unlimited). Used by
/// `ControlTable::validate_config` so an invalid candidate apply is
/// rejected as a whole (generation unchanged).
pub fn adrc_params_valid(omega_c: f32, omega_o: f32, b0: f32, limit: f32) -> bool {
    omega_c.is_finite()
        && omega_c > 0.0
        && omega_c <= ADRC_OMEGA_C_MAX
        && omega_o.is_finite()
        && omega_o > 0.0
        && omega_o <= ADRC_OMEGA_O_MAX
        && b0.is_finite()
        && b0 > 0.0
        && b0 <= ADRC_B0_MAX
        && limit.is_finite()
        && limit >= 0.0
}

/// Per-joint ADRC convenience aliases (joint 0).
pub const REG_JOINT0_ADRC_OMEGA_C: usize = REG_ADRC_JOINT0_BASE;
/// Per-joint ADRC convenience aliases (joint 0, `ωo`).
pub const REG_JOINT0_ADRC_OMEGA_O: usize = REG_ADRC_JOINT0_BASE + 0x04;
/// Per-joint ADRC convenience aliases (joint 0, `b0`).
pub const REG_JOINT0_ADRC_B0: usize = REG_ADRC_JOINT0_BASE + 0x08;
/// Per-joint ADRC convenience aliases (joint 0, limit).
pub const REG_JOINT0_ADRC_LIMIT: usize = REG_ADRC_JOINT0_BASE + 0x0C;
/// Per-joint ADRC convenience aliases (joint 1, `ωc`).
pub const REG_JOINT1_ADRC_OMEGA_C: usize = REG_ADRC_JOINT0_BASE + 0x10;
/// Per-joint ADRC convenience aliases (joint 1, `ωo`).
pub const REG_JOINT1_ADRC_OMEGA_O: usize = REG_ADRC_JOINT0_BASE + 0x14;
/// Per-joint ADRC convenience aliases (joint 1, `b0`).
pub const REG_JOINT1_ADRC_B0: usize = REG_ADRC_JOINT0_BASE + 0x18;
/// Per-joint ADRC convenience aliases (joint 1, limit).
pub const REG_JOINT1_ADRC_LIMIT: usize = REG_ADRC_JOINT0_BASE + 0x1C;
/// Per-joint ADRC convenience aliases (joint 2, `ωc`).
pub const REG_JOINT2_ADRC_OMEGA_C: usize = REG_ADRC_JOINT0_BASE + 0x20;
/// Per-joint ADRC convenience aliases (joint 2, `ωo`).
pub const REG_JOINT2_ADRC_OMEGA_O: usize = REG_ADRC_JOINT0_BASE + 0x24;
/// Per-joint ADRC convenience aliases (joint 2, `b0`).
pub const REG_JOINT2_ADRC_B0: usize = REG_ADRC_JOINT0_BASE + 0x28;
/// Per-joint ADRC convenience aliases (joint 2, limit).
pub const REG_JOINT2_ADRC_LIMIT: usize = REG_ADRC_JOINT0_BASE + 0x2C;
/// Per-joint ADRC convenience aliases (joint 3, `ωc`).
pub const REG_JOINT3_ADRC_OMEGA_C: usize = REG_ADRC_JOINT0_BASE + 0x30;
/// Per-joint ADRC convenience aliases (joint 3, `ωo`).
pub const REG_JOINT3_ADRC_OMEGA_O: usize = REG_ADRC_JOINT0_BASE + 0x34;
/// Per-joint ADRC convenience aliases (joint 3, `b0`).
pub const REG_JOINT3_ADRC_B0: usize = REG_ADRC_JOINT0_BASE + 0x38;
/// Per-joint ADRC convenience aliases (joint 3, limit).
pub const REG_JOINT3_ADRC_LIMIT: usize = REG_ADRC_JOINT0_BASE + 0x3C;

/// Return the EEPROM byte offset for sensor slot `slot` (`0..4`) `SensorBusAddr`.
pub const fn reg_sensor_bus_addr(slot: usize) -> Option<usize> {
    match slot {
        0 => Some(REG_SENSOR0_BUS_ADDR),
        1 => Some(REG_SENSOR1_BUS_ADDR),
        2 => Some(REG_SENSOR2_BUS_ADDR),
        3 => Some(REG_SENSOR3_BUS_ADDR),
        _ => None,
    }
}

/// Return the EEPROM byte offset for sensor slot `slot` (`0..4`) `SensorAnglePlane`.
pub const fn reg_sensor_angle_plane(slot: usize) -> Option<usize> {
    match slot {
        0 => Some(REG_SENSOR0_ANGLE_PLANE),
        1 => Some(REG_SENSOR1_ANGLE_PLANE),
        2 => Some(REG_SENSOR2_ANGLE_PLANE),
        3 => Some(REG_SENSOR3_ANGLE_PLANE),
        _ => None,
    }
}

/// Return the EEPROM byte offset for sensor slot `slot` (`0..4`) `SensorMagRange`.
pub const fn reg_sensor_mag_range(slot: usize) -> Option<usize> {
    match slot {
        0 => Some(REG_SENSOR0_MAG_RANGE),
        1 => Some(REG_SENSOR1_MAG_RANGE),
        2 => Some(REG_SENSOR2_MAG_RANGE),
        3 => Some(REG_SENSOR3_MAG_RANGE),
        _ => None,
    }
}

/// Return the EEPROM byte offset for motor slot `slot` (`0..4`) `DisableMode`.
pub const fn reg_motor_disable_mode(slot: usize) -> Option<usize> {
    match slot {
        0 => Some(REG_MOTOR0_DISABLE_MODE),
        1 => Some(REG_MOTOR1_DISABLE_MODE),
        2 => Some(REG_MOTOR2_DISABLE_MODE),
        3 => Some(REG_MOTOR3_DISABLE_MODE),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Volatile RAM area (`0xE0..0x17F`)
// ---------------------------------------------------------------------------
pub const REG_SECONDARY_ID: usize = 0xE1;
// 0xE0 formerly held the legacy OperatingMode register (moved to 0x12D) and
// was `(reserved)`; it now hosts the transactional apply trigger below.
// 0xE2 remains `(reserved)`: it formerly exposed the removed
// `TopologyPreset` register and is intentionally unexposed.
pub const REG_CMD_APPLY_CONFIG: usize = 0xE0;
/// Alias for [`REG_CMD_APPLY_CONFIG`].
pub const CMD_APPLY_CONFIG_REG: usize = REG_CMD_APPLY_CONFIG;
/// Kinematics coupling bitmask (`u8`, R/W, default `0x00`):
/// `0x01` `(0,1)`, `0x02` `(2,3)`, `0x04` `(1,2)`, `0x08` `(0,2)`,
/// `0x10` `(0,3)`, `0x20` `(1,3)` as 2-DOF joints.
pub const REG_COUPLING_MASK: usize = 0xE3;
pub const REG_HOMING_OFFSET: usize = 0xE4;
pub const REG_CURRENT_LIMIT: usize = 0xE8;
pub const REG_ACCELERATION_LIMIT: usize = 0xEC;
pub const REG_VELOCITY_LIMIT: usize = 0xF0;
pub const REG_MIN_POSITION_LIMIT: usize = 0xF4;
pub const REG_MAX_POSITION_LIMIT: usize = 0xF8;
pub const REG_VOLTAGE_LIMIT: usize = 0xFC;
pub const REG_TEMPERATURE_LIMIT: usize = 0x100;
pub const REG_MIN_BUS_VOLTAGE: usize = 0x104;
pub const REG_MAX_BUS_VOLTAGE: usize = 0x108;
pub const REG_POS_P_GAIN: usize = 0x10C;
pub const REG_POS_I_GAIN: usize = 0x110;
pub const REG_POS_D_GAIN: usize = 0x114;
pub const REG_VEL_P_GAIN: usize = 0x118;
pub const REG_VEL_I_GAIN: usize = 0x11C;
// Remaining PID gains moved out of `0x11C` into distinct 4-byte aligned
// non-overlapping extended slots (`0x320..0x330`), backed by sidecar fields
// in `ControlTable` (routed transparently through `read_f32`/`write_f32`).
pub const REG_VEL_D_GAIN: usize = 0x320;
pub const REG_CURRENT_P_GAIN: usize = 0x324;
pub const REG_CURRENT_I_GAIN: usize = 0x328;
pub const REG_CURRENT_D_GAIN: usize = 0x32C;

pub const REG_LED: usize = 0x120;
pub const REG_STATUS_RETURN_LEVEL: usize = 0x121;
pub const REG_REBOOT_CMD: usize = 0x122;
pub const REG_SAVE_CONFIG_CMD: usize = 0x123;
pub const REG_PROFILE_VELOCITY: usize = 0x124;
pub const REG_PROFILE_ACCELERATION: usize = 0x128;
pub const REG_TORQUE_ENABLE: usize = 0x12C;
/// Start address of the contiguous 16-byte hot-path command block (`0x12C..0x13B`).
pub const REG_COMMAND_BLOCK: usize = REG_TORQUE_ENABLE;
/// Byte length of [`CommandBlock`].
pub const COMMAND_BLOCK_LEN: usize = 16;
pub const REG_OPERATING_MODE: usize = 0x12D;
pub const REG_GOAL_POSITION: usize = 0x130;
pub const REG_GOAL_VELOCITY: usize = 0x134;
pub const REG_GOAL_CURRENT: usize = 0x138;
pub const REG_GOAL_VOLTAGE: usize = 0x13C;
pub const REG_HARDWARE_ERROR_STATUS: usize = 0x140;
pub const REG_PRESENT_TEMPERATURE: usize = 0x142;
pub const REG_PRESENT_POSITION: usize = 0x144;
pub const REG_PRESENT_VELOCITY: usize = 0x148;
pub const REG_PRESENT_CURRENT: usize = 0x14C;
pub const REG_PRESENT_VOLTAGE: usize = 0x150;
pub const REG_PRESENT_BUS_VOLTAGE: usize = 0x154;
pub const REG_FILTERED_CURRENT: usize = 0x158;
pub const REG_TRAJECTORY_POSITION: usize = 0x15C;
pub const REG_MOVING: usize = 0x160;
pub const REG_MULTI_TURN_REVOLUTIONS: usize = 0x162;
pub const REG_MULTI_TURN_ANGLE: usize = 0x166;

// Multi-zone thermal telemetry & limits
/// MOSFET telemetry register; alias of [`REG_PRESENT_TEMPERATURE`] (`0x142`, u16).
pub const REG_PRESENT_TEMP_MOSFET: usize = REG_PRESENT_TEMPERATURE;
/// MCU silicon telemetry register (`0x16A`, f32, `NAN` when unequipped).
pub const REG_PRESENT_TEMP_MCU: usize = 0x16A;
/// Motor winding telemetry register (`0x16E`, f32, `NAN` when unequipped).
pub const REG_PRESENT_TEMP_MOTOR: usize = 0x16E;
/// Base of the extended joint-angle target slot array (`0x330..0x340`, 4 × f32).
/// Moved from `0x16C` (which overlapped `REG_PRESENT_TEMP_MCU`,
/// `REG_PRESENT_TEMP_MOTOR`, `REG_TEMP_LIMIT_MCU`, `REG_TEMP_LIMIT_MOTOR`,
/// and `REG_SCAN_SENSOR0`).
pub const REG_JOINT_TARGET_BASE: usize = 0x330;
/// Number of joint-angle target slots (one per axis of a 4-axis servo).
pub const MAX_JOINTS: u8 = 4;
/// MOSFET thermal limit register; alias of [`REG_TEMPERATURE_LIMIT`] (`0x100`, f32).
pub const REG_TEMP_LIMIT_MOSFET: usize = REG_TEMPERATURE_LIMIT;
/// MCU silicon thermal limit register (`0x172`, f32).
pub const REG_TEMP_LIMIT_MCU: usize = 0x172;
/// Motor winding thermal limit register (`0x176`, f32).
pub const REG_TEMP_LIMIT_MOTOR: usize = 0x176;
/// First byte of the reserved RAM tail (`0x17A..0x17F`) for future telemetry.
pub const REG_THERMAL_RESERVED_START: usize = 0x17A;
/// Last byte of the reserved RAM tail (`0x17A..0x17F`) for future telemetry.
pub const REG_THERMAL_RESERVED_END: usize = 0x17F;

// ---------------------------------------------------------------------------
// Extended telemetry & control registers (`0x180..0x1FF`)
// ---------------------------------------------------------------------------
/// Measured DC bus current (`0x180`, f32, amperes).
pub const REG_PRESENT_BUS_CURRENT: usize = 0x180;
/// Measured DC bus power (`0x184`, f32, watts).
pub const REG_PRESENT_BUS_POWER: usize = 0x184;
/// Integrated energy (`0x188`, f32, watt-hours).
pub const REG_ACCUMULATED_ENERGY: usize = 0x188;
/// Measured FOC quadrature current Iq (`0x18C`, f32, amperes).
pub const REG_FOC_IQ_MEASURED: usize = 0x18C;
/// Measured FOC direct current Id (`0x190`, f32, amperes).
pub const REG_FOC_ID_MEASURED: usize = 0x190;
/// SVPWM modulation index (`0x194`, f32, 0..1).
pub const REG_MODULATION_INDEX: usize = 0x194;
/// Brake chopper duty cycle (`0x198`, u8, 0..255).
pub const REG_BRAKE_CHOPPER_DUTY: usize = 0x198;
/// Estimated shaft torque (`0x19C`, f32, newton-metres).
pub const REG_PRESENT_TORQUE: usize = 0x19C;
/// Estimated shaft acceleration (`0x1A0`, f32, rad/s^2).
pub const REG_PRESENT_ACCELERATION: usize = 0x1A0;
/// Goal-minus-present tracking error (`0x1A4`, f32, radians).
pub const REG_TRACKING_ERROR: usize = 0x1A4;
/// Dual-encoder gear deflection (`0x1A8`, f32, radians).
pub const REG_GEAR_DEFLECTION: usize = 0x1A8;
/// Inverse-dynamics torque feedforward (`0x1AC`, f32, newton-metres).
pub const REG_GOAL_TORQUE_FF: usize = 0x1AC;
/// Virtual joint stiffness (`0x1B0`, f32, N*m/rad).
pub const REG_IMPEDANCE_KP: usize = 0x1B0;
/// Virtual joint damping (`0x1B4`, f32, N*m*s/rad).
pub const REG_IMPEDANCE_KD: usize = 0x1B4;
/// Magnetic field magnitude (`0x1B8`, f32, millitesla).
pub const REG_MAG_FIELD_MAGNITUDE: usize = 0x1B8;
/// Magnetic sensor status flags (`0x1BC`, u8).
pub const REG_MAG_STATUS_FLAGS: usize = 0x1BC;
/// Cumulative sensor CRC error count (`0x1BE`, u16).
pub const REG_SENSOR_CRC_ERRORS: usize = 0x1BE;
/// Bus-silence watchdog timeout (`0x1C0`, u16, milliseconds; 0 disables).
pub const REG_WATCHDOG_TIMEOUT_MS: usize = 0x1C0;
/// Bus-silence watchdog remaining time (`0x1C2`, u16, milliseconds, read-only).
pub const REG_WATCHDOG_TIME_LEFT_MS: usize = 0x1C2;
/// Trajectory generator status (`0x1C4`, u8).
pub const REG_TRAJECTORY_STATUS: usize = 0x1C4;
/// In-position band indicator (`0x1C8`, f32).
pub const REG_IN_POSITION_BAND: usize = 0x1C8;
/// Position deadband half-width (`0x1CC`, f32, radians).
pub const REG_POSITION_DEADBAND: usize = 0x1CC;
/// Latest control-loop execution time (`0x1D0`, u16, microseconds).
pub const REG_LOOP_TIME_US: usize = 0x1D0;
/// Maximum observed loop jitter (`0x1D2`, u16, microseconds).
pub const REG_MAX_LOOP_JITTER_US: usize = 0x1D2;
/// RTOS CPU load (`0x1D4`, u8, percent 0..100).
pub const REG_CPU_LOAD_PCT: usize = 0x1D4;
/// Extended 32-bit hardware error flags (`0x1D8`, u32, read-only).
pub const REG_HARDWARE_ERROR_STATUS_EXT: usize = 0x1D8;
/// Lifetime operating hours (`0x1DC`, f32).
pub const REG_TOTAL_OPERATING_HOURS: usize = 0x1DC;
/// Lifetime shaft revolutions (`0x1E0`, f64).
pub const REG_TOTAL_REVOLUTIONS: usize = 0x1E0;
/// First byte of the bounded fault-history FIFO (`0x1E8..0x1F8`, 16 bytes).
pub const REG_FAULT_HISTORY: usize = 0x1E8;
/// Last byte (exclusive end) of the fault-history FIFO (`0x1F8`).
pub const REG_FAULT_HISTORY_END: usize = 0x1F8;
/// Equipped-peripheral capability bitmask (`0x1F8`, u32, read-only).
pub const REG_HARDWARE_CAPABILITIES: usize = 0x1F8;
/// Applied-config generation counter (`0x1FC`, u32, read-only).
///
/// Occupies the previously reserved tail `0x1FC..0x1FF` — no existing
/// register moves. Firmware increments it by one on every successful
/// transactional [`CMD_APPLY_CONFIG`] commit (see `ControlTable::apply_config`
/// in barefoc-core); host tooling may poll it to confirm an apply landed
/// and runners may key derived-config rebuilds off generation changes.
pub const REG_CONFIG_GENERATION: usize = 0x1FC;
/// Byte length of [`REG_CONFIG_GENERATION`] (`u32`).
pub const CONFIG_GENERATION_LEN: usize = 4;
/// Number of 4-byte records held in [`REG_FAULT_HISTORY`].
pub const FAULT_HISTORY_SLOTS: usize = 4;
/// Byte width of one [`REG_FAULT_HISTORY`] record.
pub const FAULT_RECORD_SIZE: usize = 4;

// On-demand sensor discovery read-only results (RAM area)
/// Number of sensors found by the last [`CMD_SCAN_SENSORS`] probe (`0x1BD`, u8, 0..=4, RO).
pub const REG_SCAN_SENSOR_COUNT: usize = 0x1BD;
/// Packed scan result slot 0 (`0x17A..0x17C`, 3 bytes: `[sensor_type, bus_addr_or_cs, freq_code]`, RO).
pub const REG_SCAN_SENSOR0: usize = 0x17A;
/// Packed scan result slot 1 (`0x17D..0x17F`, 3 bytes: `[sensor_type, bus_addr_or_cs, freq_code]`, RO).
pub const REG_SCAN_SENSOR1: usize = 0x17D;
/// Packed scan result slot 2 (`0x199..0x19B`, 3 bytes: `[sensor_type, bus_addr_or_cs, freq_code]`, RO).
pub const REG_SCAN_SENSOR2: usize = 0x199;
/// Packed scan result slot 3 (`0x1C5..0x1C7`, 3 bytes: `[sensor_type, bus_addr_or_cs, freq_code]`, RO).
pub const REG_SCAN_SENSOR3: usize = 0x1C5;
/// Maximum number of scan result slots in the control table.
pub const SCAN_SENSOR_SLOTS: usize = 4;
/// Byte width of each packed scan result slot (`[sensor_type, bus_addr_or_cs, freq_and_flags]`).
pub const SCAN_SENSOR_RECORD_SIZE: usize = 3;

/// Mask for the 6-bit frequency code stored in bits `0..=5` of scan record byte 2.
pub const SCAN_FREQ_CODE_MASK: u8 = 0x3F;
/// Bit shift for the 2-bit sensor health flag stored in bits `6..=7` of scan record byte 2.
pub const SCAN_FLAG_SHIFT: u8 = 6;
/// Mask for the 2-bit sensor health flag stored in bits `6..=7` of scan record byte 2.
pub const SCAN_FLAG_MASK: u8 = 0xC0;

/// Sensor scan health flag: responding normally with valid/non-zero readings.
pub const SCAN_FLAG_LIVE: u8 = 0x00;
/// Sensor scan health flag: responding, but consecutive raw `[X, Y, Z]` reads are all zero (`0.0 mT`).
pub const SCAN_FLAG_ZERO_FIELD: u8 = 0x01;
/// Sensor scan health flag: passed initial probe, but follow-up consecutive read failed (NACK / bus error).
pub const SCAN_FLAG_UNRESPONSIVE: u8 = 0x02;

/// Pack a frequency (Hz) and 2-bit health flag into scan record byte 2.
#[inline]
pub const fn pack_scan_byte2(freq_hz: u32, health_flags: u8) -> u8 {
    let freq_code = encode_scan_freq_hz(freq_hz) & SCAN_FREQ_CODE_MASK;
    let flags = (health_flags & 0x03) << SCAN_FLAG_SHIFT;
    freq_code | flags
}

/// Unpack scan record byte 2 into `(max_freq_hz, health_flags)`.
#[inline]
pub const fn unpack_scan_byte2(byte2: u8) -> (u32, u8) {
    let freq_hz = decode_scan_freq_hz(byte2 & SCAN_FREQ_CODE_MASK);
    let flags = (byte2 & SCAN_FLAG_MASK) >> SCAN_FLAG_SHIFT;
    (freq_hz, flags)
}

/// Return the RAM byte offset for scan result slot `slot` (`0..4`).
#[inline]
pub const fn reg_scan_sensor(slot: usize) -> Option<usize> {
    match slot {
        0 => Some(REG_SCAN_SENSOR0),
        1 => Some(REG_SCAN_SENSOR1),
        2 => Some(REG_SCAN_SENSOR2),
        3 => Some(REG_SCAN_SENSOR3),
        _ => None,
    }
}

/// Encode a bus frequency in Hz into a compact 6-bit code (`0..=63`) for [`REG_SCAN_SENSOR0`]..[`REG_SCAN_SENSOR3`].
#[inline]
pub const fn encode_scan_freq_hz(freq_hz: u32) -> u8 {
    match freq_hz {
        0 => 0,
        50_000 => 1,
        100_000 => 2,
        400_000 => 3,
        1_000_000 => 4,
        _ => {
            let steps = freq_hz / 100_000;
            if steps < 10 {
                10
            } else if steps > (SCAN_FREQ_CODE_MASK as u32) {
                SCAN_FREQ_CODE_MASK
            } else {
                steps as u8
            }
        }
    }
}

/// Decode a compact 6-bit frequency code (or masked byte 2) back to Hz.
#[inline]
pub const fn decode_scan_freq_hz(code: u8) -> u32 {
    match code & SCAN_FREQ_CODE_MASK {
        0 => 0,
        1 => 50_000,
        2 => 100_000,
        3 => 400_000,
        4 => 1_000_000,
        n => (n as u32) * 100_000,
    }
}

// MultiBus Extended Registers (`barefoc-multibus/src/profile.rs`)
/// Per-slot read-only `u16` capability mask + lock bit (bit 15 = locked).
pub const REG_SENSOR0_SUPPORTED_MASK: usize = 0x230;
pub const REG_SENSOR1_SUPPORTED_MASK: usize = 0x234;
pub const REG_SENSOR2_SUPPORTED_MASK: usize = 0x238;
pub const REG_SENSOR3_SUPPORTED_MASK: usize = 0x23C;
pub const REG_SENSOR_MAP: usize = 0x248;

/// Bit 15 of `Sensor{i}SupportedMask` (`0x8000`): set when the slot is locked
/// (`runtime_configurable == false`, e.g., an onboard fixed sensor).
pub const SENSOR_MASK_LOCKED_BIT: u16 = 0x8000;

/// Return the MultiBus register offset for `Sensor{slot}SupportedMask` (`0..4`).
#[inline]
pub const fn reg_sensor_supported_mask(slot: usize) -> Option<usize> {
    match slot {
        0 => Some(REG_SENSOR0_SUPPORTED_MASK),
        1 => Some(REG_SENSOR1_SUPPORTED_MASK),
        2 => Some(REG_SENSOR2_SUPPORTED_MASK),
        3 => Some(REG_SENSOR3_SUPPORTED_MASK),
        _ => None,
    }
}

/// Encode `(supported_mask, runtime_configurable)` into the wire `u16` format
/// for `Sensor{i}SupportedMask` (bit 15 = `!runtime_configurable`).
#[inline]
pub const fn encode_slot_supported_mask(supported_mask: u16, runtime_configurable: bool) -> u16 {
    (supported_mask & !SENSOR_MASK_LOCKED_BIT)
        | if runtime_configurable { 0 } else { SENSOR_MASK_LOCKED_BIT }
}

/// Decode a wire `Sensor{i}SupportedMask` `u16` into `(supported_mask, runtime_configurable)`.
#[inline]
pub const fn decode_slot_supported_mask(raw: u16) -> (u16, bool) {
    (raw & !SENSOR_MASK_LOCKED_BIT, (raw & SENSOR_MASK_LOCKED_BIT) == 0)
}

/// MultiBus calibration command register offset (`0x1D7`, free 1-byte RAM slot
/// between `REG_MOTOR3_TYPE` at `0x1D6` and `REG_HARDWARE_ERROR_STATUS_EXT` at `0x1D8`).
/// Moved from `0xB0` (which collided with motor 2's `zero_electric_angle` at `0xAE..0xB2`).
pub const REG_CALIB_CMD: usize = 0x1D7;

// ---------------------------------------------------------------------------
// Mailbox & Command Constants
// ---------------------------------------------------------------------------
/// Cross-reset RAM mailbox token (Katapult / BareBoot).
pub const CROSS_RESET_MAILBOX_TOKEN: u64 = 0x5984_E3FA_6CA1_589B;
/// Alias for [`CROSS_RESET_MAILBOX_TOKEN`].
pub const BAREBOOT_MAILBOX_TOKEN: u64 = CROSS_RESET_MAILBOX_TOKEN;

/// Value written to [`REG_CMD_REBOOT_BOOTLOADER`] (`0x0B`) to request warm reset into BareBoot.
pub const CMD_BOOTLOADER_REBOOT: u8 = 0x01;
/// Value written to [`REG_CMD_RUN_CALIBRATION`] (`0x0C`) to initiate guided runtime calibration.
pub const CMD_RUN_CALIBRATION: u8 = 0x01;
/// Value written to [`REG_CMD_SCAN_SENSORS`] (`0x0D`) to trigger on-demand sensor bus discovery.
pub const CMD_SCAN_SENSORS: u8 = 0x01;
/// Trigger value written to [`REG_REBOOT_CMD`] (`0x122`) to request BareBoot Katapult bootloader.
pub const CMD_REBOOT_BOOTLOADER: u8 = 0xF0;
/// Trigger value written to [`REG_SAVE_CONFIG_CMD`] (`0x123`) to commit EEPROM area to Flash.
pub const CMD_SAVE_CONFIG: u8 = 0x55;
/// Trigger value written to [`REG_SAVE_CONFIG_CMD`] (`0x123`) to restore hardcoded factory defaults.
pub const CMD_FACTORY_RESET: u8 = 0xAA;
/// Trigger value written to [`REG_CMD_APPLY_CONFIG`] (`0xE0`) to request a
/// transactional apply: firmware validates the staged table and, only on
/// success, commits it atomically at the next safe tick boundary and
/// increments [`REG_CONFIG_GENERATION`]. Distinct from
/// [`CMD_SAVE_CONFIG`] (Flash persistence), which remains unchanged.
pub const CMD_APPLY_CONFIG: u8 = 0x01;

/// Trigger electrical alignment (ALIGN) and auto-commit to Flash.
pub const CMD_CALIB_ALIGN: u8 = 0x01;
/// Trigger step sweep calibration.
pub const CMD_CALIB_SWEEP: u8 = 0x02;
/// Trigger manual Flash commit.
pub const CMD_CALIB_SAVE: u8 = 0x03;
/// Record current position as mechanical homing offset.
pub const CMD_CALIB_SET_ORIGIN: u8 = 0x04;

// ---------------------------------------------------------------------------
// Servo Protocol Instruction & Framing Constants
// ---------------------------------------------------------------------------
/// Standard servo instruction: ping.
pub const INST_PING: u8 = 0x01;
/// Standard servo instruction: read registers.
pub const INST_READ: u8 = 0x02;
/// Standard servo instruction: write registers.
pub const INST_WRITE: u8 = 0x03;
/// Standard servo instruction: queued action.
pub const INST_ACTION: u8 = 0x05;
/// Standard servo instruction: synchronous multi-node write.
pub const INST_SYNC_WRITE: u8 = 0x83;
/// Broadcast node identifier used for disarm and sync frames.
pub const BROADCAST_ID: u8 = 0xFE;
/// Dynamixel v2 frame header (`0xFF 0xFF 0xFD 0x00`).
pub const DXL2_HEADER: [u8; 4] = [0xFF, 0xFF, 0xFD, 0x00];

// ---------------------------------------------------------------------------
// Capability & Error Constants
// ---------------------------------------------------------------------------
/// Current sensing is fitted (capability bit 0).
pub const CAP_CURRENT_SENSE: u32 = 1 << 0;
/// A second encoder is fitted (capability bit 1).
pub const CAP_DUAL_ENCODER: u32 = 1 << 1;
/// At least one temperature channel is fitted (capability bit 2).
pub const CAP_TEMPERATURE: u32 = 1 << 2;
/// A brake chopper is fitted (capability bit 3).
pub const CAP_BRAKE_CHOPPER: u32 = 1 << 3;
/// Magnetic diagnostics are available (capability bit 4).
pub const CAP_MAGNETIC_DIAGNOSTICS: u32 = 1 << 4;
/// Bus power / energy telemetry is available (capability bit 5).
pub const CAP_POWER_TELEMETRY: u32 = 1 << 5;
/// A communication watchdog is implemented (capability bit 6).
pub const CAP_WATCHDOG: u32 = 1 << 6;
/// RTOS execution-time profiling is available (capability bit 7).
pub const CAP_RTOS_PROFILING: u32 = 1 << 7;

/// Read-only capability bitmask published at [`REG_HARDWARE_CAPABILITIES`] (`0x1F8`).
pub mod capabilities {
    pub const CURRENT_SENSE: u32 = super::CAP_CURRENT_SENSE;
    pub const DUAL_ENCODER: u32 = super::CAP_DUAL_ENCODER;
    pub const TEMPERATURE: u32 = super::CAP_TEMPERATURE;
    pub const BRAKE_CHOPPER: u32 = super::CAP_BRAKE_CHOPPER;
    pub const MAGNETIC_DIAGNOSTICS: u32 = super::CAP_MAGNETIC_DIAGNOSTICS;
    pub const POWER_TELEMETRY: u32 = super::CAP_POWER_TELEMETRY;
    pub const WATCHDOG: u32 = super::CAP_WATCHDOG;
    pub const RTOS_PROFILING: u32 = super::CAP_RTOS_PROFILING;
}

/// Extended error flag: motor stalled detected (bit 16).
pub const ERR_EXT_STALL_DETECTED: u32 = 1 << 16;
/// Extended error flag: communication watchdog expired (bit 17).
pub const ERR_EXT_BUS_WATCHDOG: u32 = 1 << 17;
/// Extended error flag: position sensor signal lost (bit 18).
pub const ERR_EXT_SENSOR_LOSS: u32 = 1 << 18;
/// Extended error flag: magnetic field fault (bit 19).
pub const ERR_EXT_MAGNET_FAULT: u32 = 1 << 19;
/// Extended error flag: motor phase open-circuit (bit 20).
pub const ERR_EXT_PHASE_OPEN: u32 = 1 << 20;

/// Bitfield flags for [`REG_HARDWARE_ERROR_STATUS_EXT`] (`0x1D8`).
pub mod error_flags_ext {
    pub const STALL_DETECTED: u32 = super::ERR_EXT_STALL_DETECTED;
    pub const BUS_WATCHDOG: u32 = super::ERR_EXT_BUS_WATCHDOG;
    pub const SENSOR_LOSS: u32 = super::ERR_EXT_SENSOR_LOSS;
    pub const MAGNET_FAULT: u32 = super::ERR_EXT_MAGNET_FAULT;
    pub const PHASE_OPEN: u32 = super::ERR_EXT_PHASE_OPEN;
}

/// Bitfield flags for the 16-bit `HardwareErrorStatus` register (`0x140`).
pub mod error_flags {
    /// Motor current exceeded CurrentLimit; outputs disarmed.
    pub const OVERCURRENT: u16 = 1 << 0;
    /// Temperature exceeded TemperatureLimit; thermal shutdown tripped.
    pub const OVERHEAT: u16 = 1 << 1;
    /// DC supply voltage exceeded MaxBusVoltage.
    pub const OVERVOLTAGE: u16 = 1 << 2;
    /// DC supply voltage dropped below MinBusVoltage.
    pub const UNDERVOLTAGE: u16 = 1 << 3;
    /// Target position requested beyond soft Min/MaxPositionLimit.
    pub const POSITION_LIMIT: u16 = 1 << 4;
    /// Velocity exceeded VelocityLimit.
    pub const VELOCITY_LIMIT: u16 = 1 << 5;
    /// Hardware driver bridge fault.
    pub const DRIVER_FAULT: u16 = 1 << 6;
    /// Flash configuration header CRC32 check failed; factory defaults loaded.
    pub const FLASH_CORRUPT: u16 = 1 << 7;
    /// Power inverter MOSFET stage exceeded its thermal limit.
    pub const OVERHEAT_MOSFET: u16 = 1 << 8;
    /// Motor stator windings exceeded their thermal limit.
    pub const OVERHEAT_MOTOR: u16 = 1 << 9;
    /// Microcontroller silicon exceeded its thermal limit.
    pub const OVERHEAT_MCU: u16 = 1 << 10;
    /// Motor stalled (position unchanged while drive effort sustained).
    pub const STALL: u16 = 1 << 11;
    /// Position sensor disconnected, CRC-failing, or magnetic field faulted.
    pub const SENSOR_FAULT: u16 = 1 << 12;
    /// Host communication watchdog expired.
    pub const COMM_TIMEOUT: u16 = 1 << 13;
    /// Stepper following-error desync exceeded threshold.
    pub const DESYNC: u16 = 1 << 14;
}

// ---------------------------------------------------------------------------
// Canonical Enums & Structs
// ---------------------------------------------------------------------------

/// Standardized smart servo operating modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OperatingMode {
    /// Closed-loop torque / current control.
    Torque = 0,
    /// Closed-loop velocity control.
    Velocity = 1,
    /// Closed-loop single-turn position control [-pi, +pi].
    Position = 2,
    /// Closed-loop continuous multi-turn extended position control.
    MultiTurnPosition = 3,
    /// Closed-loop position control with active current limiting.
    CurrentBasedPosition = 4,
    /// Open-loop direct phase voltage control.
    OpenLoopVoltage = 5,
    /// Open-loop velocity control without sensor feedback.
    OpenLoopVelocity = 6,
    /// Open-loop angle control without sensor feedback.
    OpenLoopAngle = 7,
}

impl TryFrom<u8> for OperatingMode {
    type Error = ();

    fn try_from(val: u8) -> Result<Self, Self::Error> {
        match val {
            0 => Ok(Self::Torque),
            1 => Ok(Self::Velocity),
            2 => Ok(Self::Position),
            3 => Ok(Self::MultiTurnPosition),
            4 => Ok(Self::CurrentBasedPosition),
            5 => Ok(Self::OpenLoopVoltage),
            6 => Ok(Self::OpenLoopVelocity),
            7 => Ok(Self::OpenLoopAngle),
            _ => Err(()),
        }
    }
}

/// Health / diagnostic status reported by a position sensor.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum SensorStatus {
    /// Sensor is healthy and returning fresh samples.
    #[default]
    Ok = 0,
    /// Communication bus NACK, timeout, or peripheral disconnected.
    Disconnected = 1,
    /// Frame CRC / parity check failed.
    CrcError = 2,
    /// Magnetic field out of range (too weak / too strong / loss of magnet).
    MagFieldFault = 3,
    /// Consecutive samples frozen despite commanded motion or stale timestamp.
    FrozenSample = 4,
}

impl TryFrom<u8> for SensorStatus {
    type Error = u8;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Ok),
            1 => Ok(Self::Disconnected),
            2 => Ok(Self::CrcError),
            3 => Ok(Self::MagFieldFault),
            4 => Ok(Self::FrozenSample),
            other => Err(other),
        }
    }
}

/// Physical zones monitored by the multi-zone thermal shutdown path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThermalZone {
    /// Power inverter MOSFET stage (legacy `REG_PRESENT_TEMPERATURE` channel).
    MOSFET,
    /// Microcontroller silicon (factory-calibrated internal channel).
    MCU,
    /// Motor stator windings (NTC thermistor embedded in the coils).
    MOTOR,
}

impl ThermalZone {
    /// Telemetry register offset for this zone (`usize` table index).
    pub const fn present_register(self) -> usize {
        match self {
            Self::MOSFET => REG_PRESENT_TEMP_MOSFET,
            Self::MCU => REG_PRESENT_TEMP_MCU,
            Self::MOTOR => REG_PRESENT_TEMP_MOTOR,
        }
    }

    /// Thermal limit register offset for this zone (`usize` table index).
    pub const fn limit_register(self) -> usize {
        match self {
            Self::MOSFET => REG_TEMP_LIMIT_MOSFET,
            Self::MCU => REG_TEMP_LIMIT_MCU,
            Self::MOTOR => REG_TEMP_LIMIT_MOTOR,
        }
    }

    /// `HardwareErrorStatus` bit assigned to this zone.
    pub const fn error_flag(self) -> u16 {
        match self {
            Self::MOSFET => error_flags::OVERHEAT_MOSFET,
            Self::MCU => error_flags::OVERHEAT_MCU,
            Self::MOTOR => error_flags::OVERHEAT_MOTOR,
        }
    }
}

/// Per-zone temperature snapshot. `f32::NAN` marks an unequipped zone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThermalReadings {
    /// MOSFET stage temperature in degrees Celsius.
    pub mosfet: f32,
    /// MCU silicon temperature in degrees Celsius.
    pub mcu: f32,
    /// Motor winding temperature in degrees Celsius.
    pub motor: f32,
}

impl ThermalReadings {
    /// Snapshot in which every zone is unequipped (`f32::NAN`).
    pub const fn unequipped() -> Self {
        Self {
            mosfet: f32::NAN,
            mcu: f32::NAN,
            motor: f32::NAN,
        }
    }
}

/// One 4-byte record in the bounded [`REG_FAULT_HISTORY`] FIFO.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaultRecord {
    /// Firmware fault code (`0` denotes an empty slot).
    pub code: u8,
    /// Fault zone / subsystem identifier.
    pub zone: u8,
    /// Monotonic timestamp in milliseconds (little-endian on the wire).
    pub timestamp_ms: u16,
}

impl FaultRecord {
    /// Decode a record from its four FIFO bytes.
    pub const fn from_bytes(bytes: [u8; FAULT_RECORD_SIZE]) -> Self {
        Self {
            code: bytes[0],
            zone: bytes[1],
            timestamp_ms: u16::from_le_bytes([bytes[2], bytes[3]]),
        }
    }

    /// Encode this record into its four FIFO bytes.
    pub const fn to_bytes(self) -> [u8; FAULT_RECORD_SIZE] {
        let ts = self.timestamp_ms.to_le_bytes();
        [self.code, self.zone, ts[0], ts[1]]
    }
}

/// Contiguous 16-byte hot-path command block starting at [`REG_COMMAND_BLOCK`] (`0x12C`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CommandBlock {
    /// Bridge enable (`false` = coast/disarmed, `true` = active).
    pub torque_enable: bool,
    /// Active closed- or open-loop control mode.
    pub operating_mode: OperatingMode,
    /// Target position in radians.
    pub goal_position: f32,
    /// Target velocity in rad/s.
    pub goal_velocity: f32,
    /// Target current / torque in amperes.
    pub goal_current: f32,
}

impl CommandBlock {
    /// Serialize the command block into 16 little-endian wire bytes.
    pub fn to_bytes(&self) -> [u8; COMMAND_BLOCK_LEN] {
        let mut buf = [0u8; COMMAND_BLOCK_LEN];
        buf[0] = self.torque_enable as u8;
        buf[1] = self.operating_mode as u8;
        buf[4..8].copy_from_slice(&self.goal_position.to_le_bytes());
        buf[8..12].copy_from_slice(&self.goal_velocity.to_le_bytes());
        buf[12..16].copy_from_slice(&self.goal_current.to_le_bytes());
        buf
    }
}

/// A contiguous register span transferrable in a single burst read/write
/// (`INST_READ` / `INST_WRITE` / `SYNC_WRITE` payload).
///
/// Burst blocks only *group existing contiguous registers* — every block
/// offset/length below was verified against the pre-existing memory map,
/// so no register offset is renumbered by this change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BurstBlock {
    /// Human-readable block identifier (log/diagnostic use).
    pub name: &'static str,
    /// First register byte offset (`u16` wire address domain).
    pub offset: u16,
    /// Span length in bytes.
    pub len: u16,
}

impl BurstBlock {
    /// Exclusive end offset (`offset + len`).
    pub const fn end(self) -> u16 {
        self.offset + self.len
    }

    /// Whether `[offset, offset+len)` lies inside the table plus its
    /// extended MultiBus space ([`CONTROL_TABLE_EXTENDED_SIZE`]).
    pub const fn is_valid(self) -> bool {
        (self.offset as usize) + (self.len as usize) <= CONTROL_TABLE_EXTENDED_SIZE && self.len > 0
    }

    /// Whether `[offset, offset+len)` lies inside the 512-byte table.
    pub const fn is_in_table(self) -> bool {
        (self.offset as usize) + (self.len as usize) <= CONTROL_TABLE_SIZE && self.len > 0
    }

    /// Whether absolute register `reg` lies inside this block.
    pub const fn contains(self, reg: u16) -> bool {
        reg >= self.offset && reg < self.end()
    }

    /// Block-relative index of absolute register `reg`, if contained.
    pub const fn relative_offset(self, reg: u16) -> Option<u16> {
        if self.contains(reg) {
            Some(reg - self.offset)
        } else {
            None
        }
    }
}

/// Identity/system span `0x00..0x20`: model, versions, hardware UID, node
/// id, command bytes, board node id, board name.
pub const BURST_BLOCK_SYSTEM: BurstBlock = BurstBlock {
    name: "system",
    offset: REG_MODEL_NUMBER as u16,
    len: 0x20,
};

/// Sensor/joint runtime-profile span `0x20..0x60`: joint addresses,
/// calibration voltage/valid, kinematics velocity gain, per-slot sensor
/// bus addresses, sensor range/averaging/CRC/tempco/read-mode/gain block,
/// sensor bus frequency, and PWM frequency. Covers every non-motor-bank
/// runtime-profile register written by bareConfig INI restore.
pub const BURST_BLOCK_SENSOR_BUS: BurstBlock = BurstBlock {
    name: "sensor_bus",
    offset: REG_JOINT0_ADDR as u16,
    len: 0x40,
};

/// Whole 4-motor bank span `0x60..0xE0` (4 × 32-byte slots).
pub const BURST_BLOCK_MOTOR_BANK: BurstBlock = BurstBlock {
    name: "motor_bank",
    offset: MOTOR_BANK_START as u16,
    len: (4 * MOTOR_SLOT_SIZE) as u16,
};

/// Single 32-byte motor slot span within [`BURST_BLOCK_MOTOR_BANK`].
pub const fn burst_block_motor(slot: usize) -> Option<BurstBlock> {
    match slot {
        0..=3 => Some(BurstBlock {
            name: "motor_slot",
            offset: (MOTOR_BANK_START + slot * MOTOR_SLOT_SIZE) as u16,
            len: MOTOR_SLOT_SIZE as u16,
        }),
        _ => None,
    }
}

/// Limits/gains span `0xE3..0x120`: coupling mask, homing offset, current/
/// acceleration/velocity/position/voltage/temperature limits, bus-voltage
/// window, and position/velocity/current PID gains.
pub const BURST_BLOCK_LIMITS_GAINS: BurstBlock = BurstBlock {
    name: "limits_gains",
    offset: REG_COUPLING_MASK as u16,
    len: (REG_LED - REG_COUPLING_MASK) as u16,
};

/// Hot-path command span [`REG_COMMAND_BLOCK`] (`0x12C`, 16 bytes).
pub const BURST_BLOCK_COMMAND: BurstBlock = BurstBlock {
    name: "command",
    offset: REG_COMMAND_BLOCK as u16,
    len: COMMAND_BLOCK_LEN as u16,
};

/// Telemetry span `0x140..0x16A`: error status through multi-turn angle.
pub const BURST_BLOCK_TELEMETRY: BurstBlock = BurstBlock {
    name: "telemetry",
    offset: REG_HARDWARE_ERROR_STATUS as u16,
    len: (REG_PRESENT_TEMP_MCU - REG_HARDWARE_ERROR_STATUS) as u16,
};

/// Applied-generation span ([`REG_CONFIG_GENERATION`], 4 bytes) for host polling.
pub const BURST_BLOCK_CONFIG_GENERATION: BurstBlock = BurstBlock {
    name: "config_generation",
    offset: REG_CONFIG_GENERATION as u16,
    len: CONFIG_GENERATION_LEN as u16,
};

/// Raw HIL diagnostic telemetry span ([`REG_SAMPLE_TIMESTAMP_US`], 24 bytes
/// in extended MultiBus space): timestamp, loop time, raw sensor angle and
/// phase currents in one burst read for synchronized HIL sampling.
pub const BURST_BLOCK_HIL_TELEMETRY: BurstBlock = BurstBlock {
    name: "hil_telemetry",
    offset: REG_SAMPLE_TIMESTAMP_US as u16,
    len: HIL_TELEMETRY_LEN as u16,
};

/// The three contiguous spans carrying a full runtime INI profile:
/// sensor/bus/joint profile, motor bank, and limits/gains. Writing these
/// (read-modify-write to preserve foreign bytes) plus a
/// [`CMD_APPLY_CONFIG`] trigger replaces the previous 30+ single-register
/// writes during bareConfig connect/backup/restore.
pub const RUNTIME_PROFILE_BURST_BLOCKS: &[BurstBlock] = &[
    BURST_BLOCK_SENSOR_BUS,
    BURST_BLOCK_MOTOR_BANK,
    BURST_BLOCK_LIMITS_GAINS,
];

/// `u16` wire addresses for host-side master and workbench SDKs.
pub mod bus {
    pub const REG_MODEL_NUMBER: u16 = super::REG_MODEL_NUMBER as u16;
    pub const REG_FIRMWARE_VERSION: u16 = super::REG_FIRMWARE_VERSION as u16;
    pub const REG_PROTOCOL_VERSION: u16 = super::REG_PROTOCOL_VERSION as u16;
    pub const REG_HARDWARE_UID: u16 = super::REG_HARDWARE_UID as u16;
    pub const REG_NODE_ID: u16 = super::REG_NODE_ID as u16;
    pub const NODE_ID: u16 = super::NODE_ID as u16;
    pub const REG_BOARD_NODE_ID: u16 = super::REG_BOARD_NODE_ID as u16;
    pub const REG_CMD_REBOOT_BOOTLOADER: u16 = super::REG_CMD_REBOOT_BOOTLOADER as u16;
    pub const CMD_REBOOT_BOOTLOADER_REG: u16 = super::CMD_REBOOT_BOOTLOADER_REG as u16;
    pub const REG_CMD_RUN_CALIBRATION: u16 = super::REG_CMD_RUN_CALIBRATION as u16;
    pub const CMD_RUN_CALIBRATION_REG: u16 = super::CMD_RUN_CALIBRATION_REG as u16;
    pub const REG_CMD_SCAN_SENSORS: u16 = super::REG_CMD_SCAN_SENSORS as u16;
    pub const CMD_SCAN_SENSORS_REG: u16 = super::CMD_SCAN_SENSORS_REG as u16;
    pub const REG_BOARD_NAME: u16 = super::REG_BOARD_NAME as u16;

    pub const REG_JOINT0_ADDR: u16 = super::REG_JOINT0_ADDR as u16;
    pub const REG_JOINT0_NAME: u16 = super::REG_JOINT0_NAME as u16;
    pub const REG_CALIBRATION_VOLTAGE: u16 = super::REG_CALIBRATION_VOLTAGE as u16;
    pub const CALIBRATION_VOLTAGE: u16 = super::CALIBRATION_VOLTAGE as u16;
    pub const REG_CALIBRATION_VALID: u16 = super::REG_CALIBRATION_VALID as u16;
    pub const CALIBRATION_VALID: u16 = super::CALIBRATION_VALID as u16;
    pub const REG_JOINT1_ADDR: u16 = super::REG_JOINT1_ADDR as u16;
    pub const REG_JOINT1_NAME: u16 = super::REG_JOINT1_NAME as u16;
    pub const REG_JOINT2_ADDR: u16 = super::REG_JOINT2_ADDR as u16;
    pub const REG_JOINT2_NAME: u16 = super::REG_JOINT2_NAME as u16;
    pub const REG_KP_VELOCITY: u16 = super::REG_KP_VELOCITY as u16;
    pub const KP_VELOCITY: u16 = super::KP_VELOCITY as u16;
    pub const REG_SENSOR0_BUS_ADDR: u16 = super::REG_SENSOR0_BUS_ADDR as u16;
    pub const REG_SENSOR1_BUS_ADDR: u16 = super::REG_SENSOR1_BUS_ADDR as u16;
    pub const REG_SENSOR2_BUS_ADDR: u16 = super::REG_SENSOR2_BUS_ADDR as u16;
    pub const REG_SENSOR3_BUS_ADDR: u16 = super::REG_SENSOR3_BUS_ADDR as u16;
    pub const REG_SENSOR0_ANGLE_PLANE: u16 = super::REG_SENSOR0_ANGLE_PLANE as u16;
    pub const REG_SENSOR1_ANGLE_PLANE: u16 = super::REG_SENSOR1_ANGLE_PLANE as u16;
    pub const REG_SENSOR2_ANGLE_PLANE: u16 = super::REG_SENSOR2_ANGLE_PLANE as u16;
    pub const REG_SENSOR3_ANGLE_PLANE: u16 = super::REG_SENSOR3_ANGLE_PLANE as u16;
    pub const REG_SENSOR0_MAG_RANGE: u16 = super::REG_SENSOR0_MAG_RANGE as u16;
    pub const REG_SENSOR1_MAG_RANGE: u16 = super::REG_SENSOR1_MAG_RANGE as u16;
    pub const REG_SENSOR2_MAG_RANGE: u16 = super::REG_SENSOR2_MAG_RANGE as u16;
    pub const REG_SENSOR3_MAG_RANGE: u16 = super::REG_SENSOR3_MAG_RANGE as u16;
    pub const REG_SENSOR0_TYPE: u16 = super::REG_SENSOR0_TYPE as u16;
    pub const REG_SENSOR1_TYPE: u16 = super::REG_SENSOR1_TYPE as u16;
    pub const REG_SENSOR2_TYPE: u16 = super::REG_SENSOR2_TYPE as u16;
    pub const REG_SENSOR3_TYPE: u16 = super::REG_SENSOR3_TYPE as u16;
    pub const REG_JOINT3_ADDR: u16 = super::REG_JOINT3_ADDR as u16;
    pub const REG_JOINT3_NAME: u16 = super::REG_JOINT3_NAME as u16;

    pub const REG_SENSOR_BUS_FREQ_HZ: u16 = super::REG_SENSOR_BUS_FREQ_HZ as u16;
    pub const REG_SENSOR_RANGE: u16 = super::REG_SENSOR_RANGE as u16;
    pub const REG_SENSOR_AVERAGING: u16 = super::REG_SENSOR_AVERAGING as u16;
    pub const REG_SENSOR_CRC_ENABLE: u16 = super::REG_SENSOR_CRC_ENABLE as u16;
    pub const REG_SENSOR_TEMPCO: u16 = super::REG_SENSOR_TEMPCO as u16;
    pub const REG_SENSOR_READ_MODE: u16 = super::REG_SENSOR_READ_MODE as u16;
    pub const REG_SENSOR_GAIN_CHANNEL: u16 = super::REG_SENSOR_GAIN_CHANNEL as u16;
    pub const REG_SENSOR_GAIN: u16 = super::REG_SENSOR_GAIN as u16;
    pub const REG_SENSOR_OFFSET_1: u16 = super::REG_SENSOR_OFFSET_1 as u16;
    pub const REG_SENSOR_OFFSET_2: u16 = super::REG_SENSOR_OFFSET_2 as u16;
    pub const REG_PWM_FREQUENCY_HZ: u16 = super::REG_PWM_FREQUENCY_HZ as u16;

    pub const REG_MOTOR0_BASE: u16 = super::REG_MOTOR0_BASE as u16;
    pub const REG_MOTOR1_BASE: u16 = super::REG_MOTOR1_BASE as u16;
    pub const REG_MOTOR2_BASE: u16 = super::REG_MOTOR2_BASE as u16;
    pub const REG_MOTOR3_BASE: u16 = super::REG_MOTOR3_BASE as u16;

    pub const REG_MOTOR0_POLE_PAIRS: u16 = super::REG_MOTOR0_POLE_PAIRS as u16;
    pub const REG_MOTOR0_PHASE_RESISTANCE: u16 = super::REG_MOTOR0_PHASE_RESISTANCE as u16;
    pub const REG_MOTOR0_PHASE_INDUCTANCE: u16 = super::REG_MOTOR0_PHASE_INDUCTANCE as u16;
    pub const REG_MOTOR0_KV_RATING: u16 = super::REG_MOTOR0_KV_RATING as u16;
    pub const REG_MOTOR0_ZERO_ELECTRIC_ANGLE: u16 = super::REG_MOTOR0_ZERO_ELECTRIC_ANGLE as u16;
    pub const REG_MOTOR0_SENSOR_DIRECTION: u16 = super::REG_MOTOR0_SENSOR_DIRECTION as u16;
    pub const REG_MOTOR0_SENSOR_TYPE: u16 = super::REG_MOTOR0_SENSOR_TYPE as u16;
    pub const REG_MOTOR0_VOLTAGE_ALIGN: u16 = super::REG_MOTOR0_VOLTAGE_ALIGN as u16;
    pub const REG_MOTOR0_HOMING_OFFSET: u16 = super::REG_MOTOR0_HOMING_OFFSET as u16;
    pub const REG_MOTOR0_CURRENT_OFFSET_A: u16 = super::REG_MOTOR0_CURRENT_OFFSET_A as u16;
    pub const REG_MOTOR_CURRENT_OFFSET_B_BASE: u16 =
        super::REG_MOTOR_CURRENT_OFFSET_B_BASE as u16;
    pub const REG_MOTOR0_CURRENT_OFFSET_B: u16 = super::REG_MOTOR0_CURRENT_OFFSET_B as u16;
    pub const REG_MOTOR1_CURRENT_OFFSET_B: u16 = super::REG_MOTOR1_CURRENT_OFFSET_B as u16;
    pub const REG_MOTOR2_CURRENT_OFFSET_B: u16 = super::REG_MOTOR2_CURRENT_OFFSET_B as u16;
    pub const REG_MOTOR3_CURRENT_OFFSET_B: u16 = super::REG_MOTOR3_CURRENT_OFFSET_B as u16;

    pub const REG_SECONDARY_ID: u16 = super::REG_SECONDARY_ID as u16;
    pub const REG_COUPLING_MASK: u16 = super::REG_COUPLING_MASK as u16;
    pub const REG_HOMING_OFFSET: u16 = super::REG_HOMING_OFFSET as u16;
    pub const REG_CURRENT_LIMIT: u16 = super::REG_CURRENT_LIMIT as u16;
    pub const REG_ACCELERATION_LIMIT: u16 = super::REG_ACCELERATION_LIMIT as u16;
    pub const REG_VELOCITY_LIMIT: u16 = super::REG_VELOCITY_LIMIT as u16;
    pub const REG_MIN_POSITION_LIMIT: u16 = super::REG_MIN_POSITION_LIMIT as u16;
    pub const REG_MAX_POSITION_LIMIT: u16 = super::REG_MAX_POSITION_LIMIT as u16;
    pub const REG_VOLTAGE_LIMIT: u16 = super::REG_VOLTAGE_LIMIT as u16;
    pub const REG_TEMPERATURE_LIMIT: u16 = super::REG_TEMPERATURE_LIMIT as u16;
    pub const REG_MIN_BUS_VOLTAGE: u16 = super::REG_MIN_BUS_VOLTAGE as u16;
    pub const REG_MAX_BUS_VOLTAGE: u16 = super::REG_MAX_BUS_VOLTAGE as u16;
    pub const REG_POS_P_GAIN: u16 = super::REG_POS_P_GAIN as u16;
    pub const REG_POS_I_GAIN: u16 = super::REG_POS_I_GAIN as u16;
    pub const REG_POS_D_GAIN: u16 = super::REG_POS_D_GAIN as u16;
    pub const REG_VEL_P_GAIN: u16 = super::REG_VEL_P_GAIN as u16;
    pub const REG_VEL_I_GAIN: u16 = super::REG_VEL_I_GAIN as u16;
    pub const REG_VEL_D_GAIN: u16 = super::REG_VEL_D_GAIN as u16;
    pub const REG_CURRENT_P_GAIN: u16 = super::REG_CURRENT_P_GAIN as u16;
    pub const REG_CURRENT_I_GAIN: u16 = super::REG_CURRENT_I_GAIN as u16;
    pub const REG_CURRENT_D_GAIN: u16 = super::REG_CURRENT_D_GAIN as u16;

    pub const REG_LED: u16 = super::REG_LED as u16;
    pub const REG_STATUS_RETURN_LEVEL: u16 = super::REG_STATUS_RETURN_LEVEL as u16;
    pub const REG_REBOOT_CMD: u16 = super::REG_REBOOT_CMD as u16;
    pub const REG_SAVE_CONFIG_CMD: u16 = super::REG_SAVE_CONFIG_CMD as u16;
    pub const REG_PROFILE_VELOCITY: u16 = super::REG_PROFILE_VELOCITY as u16;
    pub const REG_PROFILE_ACCELERATION: u16 = super::REG_PROFILE_ACCELERATION as u16;
    pub const REG_TORQUE_ENABLE: u16 = super::REG_TORQUE_ENABLE as u16;
    pub const REG_COMMAND_BLOCK: u16 = super::REG_COMMAND_BLOCK as u16;
    pub const REG_OPERATING_MODE: u16 = super::REG_OPERATING_MODE as u16;
    pub const REG_GOAL_POSITION: u16 = super::REG_GOAL_POSITION as u16;
    pub const REG_GOAL_VELOCITY: u16 = super::REG_GOAL_VELOCITY as u16;
    pub const REG_GOAL_CURRENT: u16 = super::REG_GOAL_CURRENT as u16;
    pub const REG_GOAL_VOLTAGE: u16 = super::REG_GOAL_VOLTAGE as u16;
    pub const REG_HARDWARE_ERROR_STATUS: u16 = super::REG_HARDWARE_ERROR_STATUS as u16;
    pub const REG_PRESENT_TEMPERATURE: u16 = super::REG_PRESENT_TEMPERATURE as u16;
    pub const REG_PRESENT_POSITION: u16 = super::REG_PRESENT_POSITION as u16;
    pub const REG_PRESENT_VELOCITY: u16 = super::REG_PRESENT_VELOCITY as u16;
    pub const REG_PRESENT_CURRENT: u16 = super::REG_PRESENT_CURRENT as u16;
    pub const REG_PRESENT_VOLTAGE: u16 = super::REG_PRESENT_VOLTAGE as u16;
    pub const REG_PRESENT_BUS_VOLTAGE: u16 = super::REG_PRESENT_BUS_VOLTAGE as u16;
    pub const REG_FILTERED_CURRENT: u16 = super::REG_FILTERED_CURRENT as u16;
    pub const REG_TRAJECTORY_POSITION: u16 = super::REG_TRAJECTORY_POSITION as u16;
    pub const REG_MOVING: u16 = super::REG_MOVING as u16;
    pub const REG_MULTI_TURN_REVOLUTIONS: u16 = super::REG_MULTI_TURN_REVOLUTIONS as u16;
    pub const REG_MULTI_TURN_ANGLE: u16 = super::REG_MULTI_TURN_ANGLE as u16;

    pub const REG_PRESENT_TEMP_MOSFET: u16 = super::REG_PRESENT_TEMP_MOSFET as u16;
    pub const REG_PRESENT_TEMP_MCU: u16 = super::REG_PRESENT_TEMP_MCU as u16;
    pub const REG_PRESENT_TEMP_MOTOR: u16 = super::REG_PRESENT_TEMP_MOTOR as u16;
    pub const REG_JOINT_TARGET_BASE: u16 = super::REG_JOINT_TARGET_BASE as u16;
    pub const REG_TEMP_LIMIT_MOSFET: u16 = super::REG_TEMP_LIMIT_MOSFET as u16;
    pub const REG_TEMP_LIMIT_MCU: u16 = super::REG_TEMP_LIMIT_MCU as u16;
    pub const REG_TEMP_LIMIT_MOTOR: u16 = super::REG_TEMP_LIMIT_MOTOR as u16;

    pub const REG_HARDWARE_CAPABILITIES: u16 = super::REG_HARDWARE_CAPABILITIES as u16;
    pub const REG_PRESENT_BUS_CURRENT: u16 = super::REG_PRESENT_BUS_CURRENT as u16;
    pub const REG_PRESENT_BUS_POWER: u16 = super::REG_PRESENT_BUS_POWER as u16;
    pub const REG_ACCUMULATED_ENERGY: u16 = super::REG_ACCUMULATED_ENERGY as u16;
    pub const REG_FOC_IQ_MEASURED: u16 = super::REG_FOC_IQ_MEASURED as u16;
    pub const REG_FOC_ID_MEASURED: u16 = super::REG_FOC_ID_MEASURED as u16;
    pub const REG_MODULATION_INDEX: u16 = super::REG_MODULATION_INDEX as u16;
    pub const REG_BRAKE_CHOPPER_DUTY: u16 = super::REG_BRAKE_CHOPPER_DUTY as u16;
    pub const REG_PRESENT_TORQUE: u16 = super::REG_PRESENT_TORQUE as u16;
    pub const REG_PRESENT_ACCELERATION: u16 = super::REG_PRESENT_ACCELERATION as u16;
    pub const REG_TRACKING_ERROR: u16 = super::REG_TRACKING_ERROR as u16;
    pub const REG_GEAR_DEFLECTION: u16 = super::REG_GEAR_DEFLECTION as u16;
    pub const REG_GOAL_TORQUE_FF: u16 = super::REG_GOAL_TORQUE_FF as u16;
    pub const REG_IMPEDANCE_KP: u16 = super::REG_IMPEDANCE_KP as u16;
    pub const REG_IMPEDANCE_KD: u16 = super::REG_IMPEDANCE_KD as u16;
    pub const REG_MAG_FIELD_MAGNITUDE: u16 = super::REG_MAG_FIELD_MAGNITUDE as u16;
    pub const REG_MAG_STATUS_FLAGS: u16 = super::REG_MAG_STATUS_FLAGS as u16;
    pub const REG_SENSOR_CRC_ERRORS: u16 = super::REG_SENSOR_CRC_ERRORS as u16;
    pub const REG_WATCHDOG_TIMEOUT_MS: u16 = super::REG_WATCHDOG_TIMEOUT_MS as u16;
    pub const REG_WATCHDOG_TIME_LEFT_MS: u16 = super::REG_WATCHDOG_TIME_LEFT_MS as u16;
    pub const REG_TRAJECTORY_STATUS: u16 = super::REG_TRAJECTORY_STATUS as u16;
    pub const REG_IN_POSITION_BAND: u16 = super::REG_IN_POSITION_BAND as u16;
    pub const REG_POSITION_DEADBAND: u16 = super::REG_POSITION_DEADBAND as u16;
    pub const REG_LOOP_TIME_US: u16 = super::REG_LOOP_TIME_US as u16;
    pub const REG_MAX_LOOP_JITTER_US: u16 = super::REG_MAX_LOOP_JITTER_US as u16;
    pub const REG_CPU_LOAD_PCT: u16 = super::REG_CPU_LOAD_PCT as u16;
    pub const REG_HARDWARE_ERROR_STATUS_EXT: u16 = super::REG_HARDWARE_ERROR_STATUS_EXT as u16;
    pub const REG_TOTAL_OPERATING_HOURS: u16 = super::REG_TOTAL_OPERATING_HOURS as u16;
    pub const REG_TOTAL_REVOLUTIONS: u16 = super::REG_TOTAL_REVOLUTIONS as u16;
    pub const REG_FAULT_HISTORY: u16 = super::REG_FAULT_HISTORY as u16;
    pub const REG_FAULT_HISTORY_END: u16 = super::REG_FAULT_HISTORY_END as u16;
    pub const REG_SCAN_SENSOR_COUNT: u16 = super::REG_SCAN_SENSOR_COUNT as u16;
    pub const REG_SCAN_SENSOR0: u16 = super::REG_SCAN_SENSOR0 as u16;
    pub const REG_SCAN_SENSOR1: u16 = super::REG_SCAN_SENSOR1 as u16;
    pub const REG_SCAN_SENSOR2: u16 = super::REG_SCAN_SENSOR2 as u16;
    pub const REG_SCAN_SENSOR3: u16 = super::REG_SCAN_SENSOR3 as u16;
    pub const REG_SENSOR0_SUPPORTED_MASK: u16 = super::REG_SENSOR0_SUPPORTED_MASK as u16;
    pub const REG_SENSOR1_SUPPORTED_MASK: u16 = super::REG_SENSOR1_SUPPORTED_MASK as u16;
    pub const REG_SENSOR2_SUPPORTED_MASK: u16 = super::REG_SENSOR2_SUPPORTED_MASK as u16;
    pub const REG_SENSOR3_SUPPORTED_MASK: u16 = super::REG_SENSOR3_SUPPORTED_MASK as u16;
    pub const REG_SENSOR_MAP: u16 = super::REG_SENSOR_MAP as u16;
    pub const REG_MOTOR0_TYPE: u16 = super::REG_MOTOR0_TYPE as u16;
    pub const REG_MOTOR1_TYPE: u16 = super::REG_MOTOR1_TYPE as u16;
    pub const REG_MOTOR2_TYPE: u16 = super::REG_MOTOR2_TYPE as u16;
    pub const REG_MOTOR3_TYPE: u16 = super::REG_MOTOR3_TYPE as u16;
    pub const REG_DRIVER0_CAPABLE_MOTOR_MASK: u16 =
        super::REG_DRIVER0_CAPABLE_MOTOR_MASK as u16;
    pub const REG_DRIVER1_CAPABLE_MOTOR_MASK: u16 =
        super::REG_DRIVER1_CAPABLE_MOTOR_MASK as u16;
    pub const REG_DRIVER2_CAPABLE_MOTOR_MASK: u16 =
        super::REG_DRIVER2_CAPABLE_MOTOR_MASK as u16;
    pub const REG_DRIVER3_CAPABLE_MOTOR_MASK: u16 =
        super::REG_DRIVER3_CAPABLE_MOTOR_MASK as u16;
    pub const REG_DRIVER0_HALF_BRIDGE_COUNT: u16 =
        super::REG_DRIVER0_HALF_BRIDGE_COUNT as u16;
    pub const REG_DRIVER1_HALF_BRIDGE_COUNT: u16 =
        super::REG_DRIVER1_HALF_BRIDGE_COUNT as u16;
    pub const REG_DRIVER2_HALF_BRIDGE_COUNT: u16 =
        super::REG_DRIVER2_HALF_BRIDGE_COUNT as u16;
    pub const REG_DRIVER3_HALF_BRIDGE_COUNT: u16 =
        super::REG_DRIVER3_HALF_BRIDGE_COUNT as u16;
    pub const REG_OUTER_CONTROLLER0_MODE: u16 = super::REG_OUTER_CONTROLLER0_MODE as u16;
    pub const REG_OUTER_CONTROLLER1_MODE: u16 = super::REG_OUTER_CONTROLLER1_MODE as u16;
    pub const REG_OUTER_CONTROLLER2_MODE: u16 = super::REG_OUTER_CONTROLLER2_MODE as u16;
    pub const REG_OUTER_CONTROLLER3_MODE: u16 = super::REG_OUTER_CONTROLLER3_MODE as u16;
    pub const REG_JOINT0_ADRC_OMEGA_C: u16 = super::REG_JOINT0_ADRC_OMEGA_C as u16;
    pub const REG_JOINT0_ADRC_OMEGA_O: u16 = super::REG_JOINT0_ADRC_OMEGA_O as u16;
    pub const REG_JOINT0_ADRC_B0: u16 = super::REG_JOINT0_ADRC_B0 as u16;
    pub const REG_JOINT0_ADRC_LIMIT: u16 = super::REG_JOINT0_ADRC_LIMIT as u16;
    pub const REG_JOINT1_ADRC_OMEGA_C: u16 = super::REG_JOINT1_ADRC_OMEGA_C as u16;
    pub const REG_JOINT1_ADRC_OMEGA_O: u16 = super::REG_JOINT1_ADRC_OMEGA_O as u16;
    pub const REG_JOINT1_ADRC_B0: u16 = super::REG_JOINT1_ADRC_B0 as u16;
    pub const REG_JOINT1_ADRC_LIMIT: u16 = super::REG_JOINT1_ADRC_LIMIT as u16;
    pub const REG_JOINT2_ADRC_OMEGA_C: u16 = super::REG_JOINT2_ADRC_OMEGA_C as u16;
    pub const REG_JOINT2_ADRC_OMEGA_O: u16 = super::REG_JOINT2_ADRC_OMEGA_O as u16;
    pub const REG_JOINT2_ADRC_B0: u16 = super::REG_JOINT2_ADRC_B0 as u16;
    pub const REG_JOINT2_ADRC_LIMIT: u16 = super::REG_JOINT2_ADRC_LIMIT as u16;
    pub const REG_JOINT3_ADRC_OMEGA_C: u16 = super::REG_JOINT3_ADRC_OMEGA_C as u16;
    pub const REG_JOINT3_ADRC_OMEGA_O: u16 = super::REG_JOINT3_ADRC_OMEGA_O as u16;
    pub const REG_JOINT3_ADRC_B0: u16 = super::REG_JOINT3_ADRC_B0 as u16;
    pub const REG_JOINT3_ADRC_LIMIT: u16 = super::REG_JOINT3_ADRC_LIMIT as u16;
    pub const REG_CALIB_CMD: u16 = super::REG_CALIB_CMD as u16;
    pub const REG_CMD_APPLY_CONFIG: u16 = super::REG_CMD_APPLY_CONFIG as u16;
    pub const CMD_APPLY_CONFIG_REG: u16 = super::CMD_APPLY_CONFIG_REG as u16;
    pub const REG_CONFIG_GENERATION: u16 = super::REG_CONFIG_GENERATION as u16;
    pub const REG_SAMPLE_TIMESTAMP_US: u16 = super::REG_SAMPLE_TIMESTAMP_US as u16;
    pub const REG_SAMPLE_LOOP_TIME_US: u16 = super::REG_SAMPLE_LOOP_TIME_US as u16;
    pub const REG_RAW_SENSOR_ANGLE: u16 = super::REG_RAW_SENSOR_ANGLE as u16;
    pub const REG_PHASE_CURRENT_A: u16 = super::REG_PHASE_CURRENT_A as u16;
    pub const REG_PHASE_CURRENT_B: u16 = super::REG_PHASE_CURRENT_B as u16;
    pub const REG_PHASE_CURRENT_C: u16 = super::REG_PHASE_CURRENT_C as u16;
}

/// `usize` byte offsets for firmware `[u8; CONTROL_TABLE_SIZE]` tables.
pub mod offsets {
    pub const REG_MODEL_NUMBER: usize = super::REG_MODEL_NUMBER;
    pub const REG_FIRMWARE_VERSION: usize = super::REG_FIRMWARE_VERSION;
    pub const REG_PROTOCOL_VERSION: usize = super::REG_PROTOCOL_VERSION;
    pub const REG_HARDWARE_UID: usize = super::REG_HARDWARE_UID;
    pub const REG_NODE_ID: usize = super::REG_NODE_ID;
    pub const NODE_ID: usize = super::NODE_ID;
    pub const REG_CMD_REBOOT_BOOTLOADER: usize = super::REG_CMD_REBOOT_BOOTLOADER;
    pub const CMD_REBOOT_BOOTLOADER_REG: usize = super::CMD_REBOOT_BOOTLOADER_REG;
    pub const REG_CMD_RUN_CALIBRATION: usize = super::REG_CMD_RUN_CALIBRATION;
    pub const CMD_RUN_CALIBRATION_REG: usize = super::CMD_RUN_CALIBRATION_REG;
    pub const REG_CMD_SCAN_SENSORS: usize = super::REG_CMD_SCAN_SENSORS;
    pub const CMD_SCAN_SENSORS_REG: usize = super::CMD_SCAN_SENSORS_REG;
    pub const REG_BOARD_NODE_ID: usize = super::REG_BOARD_NODE_ID;
    pub const REG_BOARD_NAME: usize = super::REG_BOARD_NAME;
    pub const REG_JOINT0_ADDR: usize = super::REG_JOINT0_ADDR;
    pub const REG_JOINT0_NAME: usize = super::REG_JOINT0_NAME;
    pub const REG_CALIBRATION_VOLTAGE: usize = super::REG_CALIBRATION_VOLTAGE;
    pub const CALIBRATION_VOLTAGE: usize = super::CALIBRATION_VOLTAGE;
    pub const REG_CALIBRATION_VALID: usize = super::REG_CALIBRATION_VALID;
    pub const CALIBRATION_VALID: usize = super::CALIBRATION_VALID;
    pub const REG_JOINT1_ADDR: usize = super::REG_JOINT1_ADDR;
    pub const REG_JOINT1_NAME: usize = super::REG_JOINT1_NAME;
    pub const REG_JOINT2_ADDR: usize = super::REG_JOINT2_ADDR;
    pub const REG_JOINT2_NAME: usize = super::REG_JOINT2_NAME;
    pub const REG_KP_VELOCITY: usize = super::REG_KP_VELOCITY;
    pub const KP_VELOCITY: usize = super::KP_VELOCITY;
    pub const REG_SENSOR0_BUS_ADDR: usize = super::REG_SENSOR0_BUS_ADDR;
    pub const REG_SENSOR1_BUS_ADDR: usize = super::REG_SENSOR1_BUS_ADDR;
    pub const REG_SENSOR2_BUS_ADDR: usize = super::REG_SENSOR2_BUS_ADDR;
    pub const REG_SENSOR3_BUS_ADDR: usize = super::REG_SENSOR3_BUS_ADDR;
    pub const REG_SENSOR0_ANGLE_PLANE: usize = super::REG_SENSOR0_ANGLE_PLANE;
    pub const REG_SENSOR1_ANGLE_PLANE: usize = super::REG_SENSOR1_ANGLE_PLANE;
    pub const REG_SENSOR2_ANGLE_PLANE: usize = super::REG_SENSOR2_ANGLE_PLANE;
    pub const REG_SENSOR3_ANGLE_PLANE: usize = super::REG_SENSOR3_ANGLE_PLANE;
    pub const REG_SENSOR0_MAG_RANGE: usize = super::REG_SENSOR0_MAG_RANGE;
    pub const REG_SENSOR1_MAG_RANGE: usize = super::REG_SENSOR1_MAG_RANGE;
    pub const REG_SENSOR2_MAG_RANGE: usize = super::REG_SENSOR2_MAG_RANGE;
    pub const REG_SENSOR3_MAG_RANGE: usize = super::REG_SENSOR3_MAG_RANGE;
    pub const REG_SENSOR0_TYPE: usize = super::REG_SENSOR0_TYPE;
    pub const REG_SENSOR1_TYPE: usize = super::REG_SENSOR1_TYPE;
    pub const REG_SENSOR2_TYPE: usize = super::REG_SENSOR2_TYPE;
    pub const REG_SENSOR3_TYPE: usize = super::REG_SENSOR3_TYPE;
    pub const REG_JOINT3_ADDR: usize = super::REG_JOINT3_ADDR;
    pub const REG_JOINT3_NAME: usize = super::REG_JOINT3_NAME;
    pub const REG_SENSOR_BUS_FREQ_HZ: usize = super::REG_SENSOR_BUS_FREQ_HZ;
    pub const REG_SENSOR_RANGE: usize = super::REG_SENSOR_RANGE;
    pub const REG_SENSOR_AVERAGING: usize = super::REG_SENSOR_AVERAGING;
    pub const REG_SENSOR_CRC_ENABLE: usize = super::REG_SENSOR_CRC_ENABLE;
    pub const REG_SENSOR_TEMPCO: usize = super::REG_SENSOR_TEMPCO;
    pub const REG_SENSOR_READ_MODE: usize = super::REG_SENSOR_READ_MODE;
    pub const REG_SENSOR_GAIN_CHANNEL: usize = super::REG_SENSOR_GAIN_CHANNEL;
    pub const REG_SENSOR_GAIN: usize = super::REG_SENSOR_GAIN;
    pub const REG_SENSOR_OFFSET_1: usize = super::REG_SENSOR_OFFSET_1;
    pub const REG_SENSOR_OFFSET_2: usize = super::REG_SENSOR_OFFSET_2;
    pub const REG_PWM_FREQUENCY_HZ: usize = super::REG_PWM_FREQUENCY_HZ;
    pub const REG_MOTOR0_BASE: usize = super::REG_MOTOR0_BASE;
    pub const REG_MOTOR1_BASE: usize = super::REG_MOTOR1_BASE;
    pub const REG_MOTOR2_BASE: usize = super::REG_MOTOR2_BASE;
    pub const REG_MOTOR3_BASE: usize = super::REG_MOTOR3_BASE;
    pub const REG_MOTOR0_POLE_PAIRS: usize = super::REG_MOTOR0_POLE_PAIRS;
    pub const REG_MOTOR0_PHASE_RESISTANCE: usize = super::REG_MOTOR0_PHASE_RESISTANCE;
    pub const REG_MOTOR0_PHASE_INDUCTANCE: usize = super::REG_MOTOR0_PHASE_INDUCTANCE;
    pub const REG_MOTOR0_KV_RATING: usize = super::REG_MOTOR0_KV_RATING;
    pub const REG_MOTOR0_ZERO_ELECTRIC_ANGLE: usize = super::REG_MOTOR0_ZERO_ELECTRIC_ANGLE;
    pub const REG_MOTOR0_SENSOR_DIRECTION: usize = super::REG_MOTOR0_SENSOR_DIRECTION;
    pub const REG_MOTOR0_SENSOR_TYPE: usize = super::REG_MOTOR0_SENSOR_TYPE;
    pub const REG_MOTOR0_VOLTAGE_ALIGN: usize = super::REG_MOTOR0_VOLTAGE_ALIGN;
    pub const REG_MOTOR0_HOMING_OFFSET: usize = super::REG_MOTOR0_HOMING_OFFSET;
    pub const REG_MOTOR0_CURRENT_OFFSET_A: usize = super::REG_MOTOR0_CURRENT_OFFSET_A;
    #[allow(non_upper_case_globals)]
    pub const REG_MOTORx_POLE_PAIRS: usize = super::REG_MOTORx_POLE_PAIRS;
    #[allow(non_upper_case_globals)]
    pub const REG_MOTORx_PHASE_RESISTANCE: usize = super::REG_MOTORx_PHASE_RESISTANCE;
    #[allow(non_upper_case_globals)]
    pub const REG_MOTORx_PHASE_INDUCTANCE: usize = super::REG_MOTORx_PHASE_INDUCTANCE;
    #[allow(non_upper_case_globals)]
    pub const REG_MOTORx_KV_RATING: usize = super::REG_MOTORx_KV_RATING;
    #[allow(non_upper_case_globals)]
    pub const REG_MOTORx_ZERO_ELECTRIC_ANGLE: usize = super::REG_MOTORx_ZERO_ELECTRIC_ANGLE;
    #[allow(non_upper_case_globals)]
    pub const REG_MOTORx_SENSOR_DIRECTION: usize = super::REG_MOTORx_SENSOR_DIRECTION;
    #[allow(non_upper_case_globals)]
    pub const REG_MOTORx_SENSOR_TYPE: usize = super::REG_MOTORx_SENSOR_TYPE;
    #[allow(non_upper_case_globals)]
    pub const REG_MOTORx_VOLTAGE_ALIGN: usize = super::REG_MOTORx_VOLTAGE_ALIGN;
    #[allow(non_upper_case_globals)]
    pub const REG_MOTORx_HOMING_OFFSET: usize = super::REG_MOTORx_HOMING_OFFSET;
    #[allow(non_upper_case_globals)]
    pub const REG_MOTORx_CURRENT_OFFSET_A: usize = super::REG_MOTORx_CURRENT_OFFSET_A;
    pub const REG_MOTOR_CURRENT_OFFSET_B_BASE: usize = super::REG_MOTOR_CURRENT_OFFSET_B_BASE;
    pub const REG_MOTOR0_CURRENT_OFFSET_B: usize = super::REG_MOTOR0_CURRENT_OFFSET_B;
    pub const REG_MOTOR1_CURRENT_OFFSET_B: usize = super::REG_MOTOR1_CURRENT_OFFSET_B;
    pub const REG_MOTOR2_CURRENT_OFFSET_B: usize = super::REG_MOTOR2_CURRENT_OFFSET_B;
    pub const REG_MOTOR3_CURRENT_OFFSET_B: usize = super::REG_MOTOR3_CURRENT_OFFSET_B;
    pub const REG_SECONDARY_ID: usize = super::REG_SECONDARY_ID;
    pub const REG_COUPLING_MASK: usize = super::REG_COUPLING_MASK;
    pub const REG_HOMING_OFFSET: usize = super::REG_HOMING_OFFSET;
    pub const REG_CURRENT_LIMIT: usize = super::REG_CURRENT_LIMIT;
    pub const REG_ACCELERATION_LIMIT: usize = super::REG_ACCELERATION_LIMIT;
    pub const REG_VELOCITY_LIMIT: usize = super::REG_VELOCITY_LIMIT;
    pub const REG_MIN_POSITION_LIMIT: usize = super::REG_MIN_POSITION_LIMIT;
    pub const REG_MAX_POSITION_LIMIT: usize = super::REG_MAX_POSITION_LIMIT;
    pub const REG_VOLTAGE_LIMIT: usize = super::REG_VOLTAGE_LIMIT;
    pub const REG_TEMPERATURE_LIMIT: usize = super::REG_TEMPERATURE_LIMIT;
    pub const REG_MIN_BUS_VOLTAGE: usize = super::REG_MIN_BUS_VOLTAGE;
    pub const REG_MAX_BUS_VOLTAGE: usize = super::REG_MAX_BUS_VOLTAGE;
    pub const REG_POS_P_GAIN: usize = super::REG_POS_P_GAIN;
    pub const REG_POS_I_GAIN: usize = super::REG_POS_I_GAIN;
    pub const REG_POS_D_GAIN: usize = super::REG_POS_D_GAIN;
    pub const REG_VEL_P_GAIN: usize = super::REG_VEL_P_GAIN;
    pub const REG_VEL_I_GAIN: usize = super::REG_VEL_I_GAIN;
    pub const REG_VEL_D_GAIN: usize = super::REG_VEL_D_GAIN;
    pub const REG_CURRENT_P_GAIN: usize = super::REG_CURRENT_P_GAIN;
    pub const REG_CURRENT_I_GAIN: usize = super::REG_CURRENT_I_GAIN;
    pub const REG_CURRENT_D_GAIN: usize = super::REG_CURRENT_D_GAIN;
    pub const REG_LED: usize = super::REG_LED;
    pub const REG_STATUS_RETURN_LEVEL: usize = super::REG_STATUS_RETURN_LEVEL;
    pub const REG_REBOOT_CMD: usize = super::REG_REBOOT_CMD;
    pub const REG_SAVE_CONFIG_CMD: usize = super::REG_SAVE_CONFIG_CMD;
    pub const REG_PROFILE_VELOCITY: usize = super::REG_PROFILE_VELOCITY;
    pub const REG_PROFILE_ACCELERATION: usize = super::REG_PROFILE_ACCELERATION;
    pub const REG_TORQUE_ENABLE: usize = super::REG_TORQUE_ENABLE;
    pub const REG_COMMAND_BLOCK: usize = super::REG_COMMAND_BLOCK;
    pub const REG_OPERATING_MODE: usize = super::REG_OPERATING_MODE;
    pub const REG_GOAL_POSITION: usize = super::REG_GOAL_POSITION;
    pub const REG_GOAL_VELOCITY: usize = super::REG_GOAL_VELOCITY;
    pub const REG_GOAL_CURRENT: usize = super::REG_GOAL_CURRENT;
    pub const REG_GOAL_VOLTAGE: usize = super::REG_GOAL_VOLTAGE;
    pub const REG_HARDWARE_ERROR_STATUS: usize = super::REG_HARDWARE_ERROR_STATUS;
    pub const REG_PRESENT_TEMPERATURE: usize = super::REG_PRESENT_TEMPERATURE;
    pub const REG_PRESENT_POSITION: usize = super::REG_PRESENT_POSITION;
    pub const REG_PRESENT_VELOCITY: usize = super::REG_PRESENT_VELOCITY;
    pub const REG_PRESENT_CURRENT: usize = super::REG_PRESENT_CURRENT;
    pub const REG_PRESENT_VOLTAGE: usize = super::REG_PRESENT_VOLTAGE;
    pub const REG_PRESENT_BUS_VOLTAGE: usize = super::REG_PRESENT_BUS_VOLTAGE;
    pub const REG_FILTERED_CURRENT: usize = super::REG_FILTERED_CURRENT;
    pub const REG_TRAJECTORY_POSITION: usize = super::REG_TRAJECTORY_POSITION;
    pub const REG_MOVING: usize = super::REG_MOVING;
    pub const REG_MULTI_TURN_REVOLUTIONS: usize = super::REG_MULTI_TURN_REVOLUTIONS;
    pub const REG_MULTI_TURN_ANGLE: usize = super::REG_MULTI_TURN_ANGLE;
    pub const REG_PRESENT_TEMP_MOSFET: usize = super::REG_PRESENT_TEMP_MOSFET;
    pub const REG_PRESENT_TEMP_MCU: usize = super::REG_PRESENT_TEMP_MCU;
    pub const REG_PRESENT_TEMP_MOTOR: usize = super::REG_PRESENT_TEMP_MOTOR;
    pub const REG_JOINT_TARGET_BASE: usize = super::REG_JOINT_TARGET_BASE;
    pub const REG_TEMP_LIMIT_MOSFET: usize = super::REG_TEMP_LIMIT_MOSFET;
    pub const REG_TEMP_LIMIT_MCU: usize = super::REG_TEMP_LIMIT_MCU;
    pub const REG_TEMP_LIMIT_MOTOR: usize = super::REG_TEMP_LIMIT_MOTOR;
    pub const REG_THERMAL_RESERVED_START: usize = super::REG_THERMAL_RESERVED_START;
    pub const REG_THERMAL_RESERVED_END: usize = super::REG_THERMAL_RESERVED_END;
    pub const REG_HARDWARE_CAPABILITIES: usize = super::REG_HARDWARE_CAPABILITIES;
    pub const REG_PRESENT_BUS_CURRENT: usize = super::REG_PRESENT_BUS_CURRENT;
    pub const REG_PRESENT_BUS_POWER: usize = super::REG_PRESENT_BUS_POWER;
    pub const REG_ACCUMULATED_ENERGY: usize = super::REG_ACCUMULATED_ENERGY;
    pub const REG_FOC_IQ_MEASURED: usize = super::REG_FOC_IQ_MEASURED;
    pub const REG_FOC_ID_MEASURED: usize = super::REG_FOC_ID_MEASURED;
    pub const REG_MODULATION_INDEX: usize = super::REG_MODULATION_INDEX;
    pub const REG_BRAKE_CHOPPER_DUTY: usize = super::REG_BRAKE_CHOPPER_DUTY;
    pub const REG_PRESENT_TORQUE: usize = super::REG_PRESENT_TORQUE;
    pub const REG_PRESENT_ACCELERATION: usize = super::REG_PRESENT_ACCELERATION;
    pub const REG_TRACKING_ERROR: usize = super::REG_TRACKING_ERROR;
    pub const REG_GEAR_DEFLECTION: usize = super::REG_GEAR_DEFLECTION;
    pub const REG_GOAL_TORQUE_FF: usize = super::REG_GOAL_TORQUE_FF;
    pub const REG_IMPEDANCE_KP: usize = super::REG_IMPEDANCE_KP;
    pub const REG_IMPEDANCE_KD: usize = super::REG_IMPEDANCE_KD;
    pub const REG_MAG_FIELD_MAGNITUDE: usize = super::REG_MAG_FIELD_MAGNITUDE;
    pub const REG_MAG_STATUS_FLAGS: usize = super::REG_MAG_STATUS_FLAGS;
    pub const REG_SENSOR_CRC_ERRORS: usize = super::REG_SENSOR_CRC_ERRORS;
    pub const REG_WATCHDOG_TIMEOUT_MS: usize = super::REG_WATCHDOG_TIMEOUT_MS;
    pub const REG_WATCHDOG_TIME_LEFT_MS: usize = super::REG_WATCHDOG_TIME_LEFT_MS;
    pub const REG_TRAJECTORY_STATUS: usize = super::REG_TRAJECTORY_STATUS;
    pub const REG_IN_POSITION_BAND: usize = super::REG_IN_POSITION_BAND;
    pub const REG_POSITION_DEADBAND: usize = super::REG_POSITION_DEADBAND;
    pub const REG_LOOP_TIME_US: usize = super::REG_LOOP_TIME_US;
    pub const REG_MAX_LOOP_JITTER_US: usize = super::REG_MAX_LOOP_JITTER_US;
    pub const REG_CPU_LOAD_PCT: usize = super::REG_CPU_LOAD_PCT;
    pub const REG_HARDWARE_ERROR_STATUS_EXT: usize = super::REG_HARDWARE_ERROR_STATUS_EXT;
    pub const REG_TOTAL_OPERATING_HOURS: usize = super::REG_TOTAL_OPERATING_HOURS;
    pub const REG_TOTAL_REVOLUTIONS: usize = super::REG_TOTAL_REVOLUTIONS;
    pub const REG_FAULT_HISTORY: usize = super::REG_FAULT_HISTORY;
    pub const REG_FAULT_HISTORY_END: usize = super::REG_FAULT_HISTORY_END;
    pub const REG_SCAN_SENSOR_COUNT: usize = super::REG_SCAN_SENSOR_COUNT;
    pub const REG_SCAN_SENSOR0: usize = super::REG_SCAN_SENSOR0;
    pub const REG_SCAN_SENSOR1: usize = super::REG_SCAN_SENSOR1;
    pub const REG_SCAN_SENSOR2: usize = super::REG_SCAN_SENSOR2;
    pub const REG_SCAN_SENSOR3: usize = super::REG_SCAN_SENSOR3;
    pub const REG_SENSOR0_SUPPORTED_MASK: usize = super::REG_SENSOR0_SUPPORTED_MASK;
    pub const REG_SENSOR1_SUPPORTED_MASK: usize = super::REG_SENSOR1_SUPPORTED_MASK;
    pub const REG_SENSOR2_SUPPORTED_MASK: usize = super::REG_SENSOR2_SUPPORTED_MASK;
    pub const REG_SENSOR3_SUPPORTED_MASK: usize = super::REG_SENSOR3_SUPPORTED_MASK;
    pub const REG_SENSOR_MAP: usize = super::REG_SENSOR_MAP;
    pub const REG_MOTOR0_TYPE: usize = super::REG_MOTOR0_TYPE;
    pub const REG_MOTOR1_TYPE: usize = super::REG_MOTOR1_TYPE;
    pub const REG_MOTOR2_TYPE: usize = super::REG_MOTOR2_TYPE;
    pub const REG_MOTOR3_TYPE: usize = super::REG_MOTOR3_TYPE;
    pub const REG_DRIVER0_CAPABLE_MOTOR_MASK: usize = super::REG_DRIVER0_CAPABLE_MOTOR_MASK;
    pub const REG_DRIVER1_CAPABLE_MOTOR_MASK: usize = super::REG_DRIVER1_CAPABLE_MOTOR_MASK;
    pub const REG_DRIVER2_CAPABLE_MOTOR_MASK: usize = super::REG_DRIVER2_CAPABLE_MOTOR_MASK;
    pub const REG_DRIVER3_CAPABLE_MOTOR_MASK: usize = super::REG_DRIVER3_CAPABLE_MOTOR_MASK;
    pub const REG_DRIVER0_HALF_BRIDGE_COUNT: usize = super::REG_DRIVER0_HALF_BRIDGE_COUNT;
    pub const REG_DRIVER1_HALF_BRIDGE_COUNT: usize = super::REG_DRIVER1_HALF_BRIDGE_COUNT;
    pub const REG_DRIVER2_HALF_BRIDGE_COUNT: usize = super::REG_DRIVER2_HALF_BRIDGE_COUNT;
    pub const REG_DRIVER3_HALF_BRIDGE_COUNT: usize = super::REG_DRIVER3_HALF_BRIDGE_COUNT;
    pub const REG_OUTER_CONTROLLER0_MODE: usize = super::REG_OUTER_CONTROLLER0_MODE;
    pub const REG_OUTER_CONTROLLER1_MODE: usize = super::REG_OUTER_CONTROLLER1_MODE;
    pub const REG_OUTER_CONTROLLER2_MODE: usize = super::REG_OUTER_CONTROLLER2_MODE;
    pub const REG_OUTER_CONTROLLER3_MODE: usize = super::REG_OUTER_CONTROLLER3_MODE;
    pub const REG_JOINT0_ADRC_OMEGA_C: usize = super::REG_JOINT0_ADRC_OMEGA_C;
    pub const REG_JOINT0_ADRC_OMEGA_O: usize = super::REG_JOINT0_ADRC_OMEGA_O;
    pub const REG_JOINT0_ADRC_B0: usize = super::REG_JOINT0_ADRC_B0;
    pub const REG_JOINT0_ADRC_LIMIT: usize = super::REG_JOINT0_ADRC_LIMIT;
    pub const REG_JOINT1_ADRC_OMEGA_C: usize = super::REG_JOINT1_ADRC_OMEGA_C;
    pub const REG_JOINT1_ADRC_OMEGA_O: usize = super::REG_JOINT1_ADRC_OMEGA_O;
    pub const REG_JOINT1_ADRC_B0: usize = super::REG_JOINT1_ADRC_B0;
    pub const REG_JOINT1_ADRC_LIMIT: usize = super::REG_JOINT1_ADRC_LIMIT;
    pub const REG_JOINT2_ADRC_OMEGA_C: usize = super::REG_JOINT2_ADRC_OMEGA_C;
    pub const REG_JOINT2_ADRC_OMEGA_O: usize = super::REG_JOINT2_ADRC_OMEGA_O;
    pub const REG_JOINT2_ADRC_B0: usize = super::REG_JOINT2_ADRC_B0;
    pub const REG_JOINT2_ADRC_LIMIT: usize = super::REG_JOINT2_ADRC_LIMIT;
    pub const REG_JOINT3_ADRC_OMEGA_C: usize = super::REG_JOINT3_ADRC_OMEGA_C;
    pub const REG_JOINT3_ADRC_OMEGA_O: usize = super::REG_JOINT3_ADRC_OMEGA_O;
    pub const REG_JOINT3_ADRC_B0: usize = super::REG_JOINT3_ADRC_B0;
    pub const REG_JOINT3_ADRC_LIMIT: usize = super::REG_JOINT3_ADRC_LIMIT;
    pub const REG_CALIB_CMD: usize = super::REG_CALIB_CMD;
    pub const REG_CMD_APPLY_CONFIG: usize = super::REG_CMD_APPLY_CONFIG;
    pub const CMD_APPLY_CONFIG_REG: usize = super::CMD_APPLY_CONFIG_REG;
    pub const REG_CONFIG_GENERATION: usize = super::REG_CONFIG_GENERATION;
    pub const REG_SAMPLE_TIMESTAMP_US: usize = super::REG_SAMPLE_TIMESTAMP_US;
    pub const REG_SAMPLE_LOOP_TIME_US: usize = super::REG_SAMPLE_LOOP_TIME_US;
    pub const REG_RAW_SENSOR_ANGLE: usize = super::REG_RAW_SENSOR_ANGLE;
    pub const REG_PHASE_CURRENT_A: usize = super::REG_PHASE_CURRENT_A;
    pub const REG_PHASE_CURRENT_B: usize = super::REG_PHASE_CURRENT_B;
    pub const REG_PHASE_CURRENT_C: usize = super::REG_PHASE_CURRENT_C;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensor_type_round_trip() {
        let variants = [
            (0, SensorType::None, "none", SensorTransport::None),
            (1, SensorType::Virtual, "virtual", SensorTransport::Virtual),
            (2, SensorType::Tmag5273, "tmag5273", SensorTransport::I2c),
            (3, SensorType::As5600, "as5600", SensorTransport::I2c),
            (4, SensorType::As5048b, "as5048b", SensorTransport::I2c),
            (5, SensorType::Mt6701, "mt6701", SensorTransport::Ssi),
            (6, SensorType::As5047p, "as5047p", SensorTransport::Spi),
            (7, SensorType::As5048a, "as5048a", SensorTransport::Spi),
            (8, SensorType::Ma730, "ma730", SensorTransport::Spi),
            (9, SensorType::GenericSsi, "generic_ssi", SensorTransport::Ssi),
            (10, SensorType::Qei, "qei", SensorTransport::Qei),
            (11, SensorType::Hall, "hall", SensorTransport::Hall),
        ];
        for (raw, expected, name, transport) in variants {
            assert_eq!(SensorType::try_from(raw), Ok(expected));
            assert_eq!(expected.as_str(), name);
            assert_eq!(SensorType::from_str_name(name), Some(expected));
            assert_eq!(expected.transport(), transport);
        }
        assert_eq!(SensorType::try_from(99), Err(99));
        assert_eq!(SensorType::from_str_name("unknown"), None);

        let i2c_mask = SensorType::default_mask_for_protocol("i2c");
        assert_eq!(
            i2c_mask,
            SensorType::Tmag5273.bit() | SensorType::As5600.bit() | SensorType::As5048b.bit()
        );
        let spi_mask = SensorType::default_mask_for_protocol("spi");
        assert_eq!(
            spi_mask,
            SensorType::Mt6701.bit()
                | SensorType::As5047p.bit()
                | SensorType::As5048a.bit()
                | SensorType::Ma730.bit()
                | SensorType::GenericSsi.bit()
        );

        let locked = encode_slot_supported_mask(SensorType::Mt6701.bit(), false);
        assert_ne!(locked & SENSOR_MASK_LOCKED_BIT, 0);
        assert_eq!(decode_slot_supported_mask(locked), (SensorType::Mt6701.bit(), false));
        let unlocked = encode_slot_supported_mask(i2c_mask, true);
        assert_eq!(unlocked & SENSOR_MASK_LOCKED_BIT, 0);
        assert_eq!(decode_slot_supported_mask(unlocked), (i2c_mask, true));
    }

    #[test]
    fn per_slot_sensor_registers_are_in_eeprom() {
        for slot in 0..4 {
            let ty = reg_sensor_type(slot).unwrap();
            let addr = reg_sensor_bus_addr(slot).unwrap();
            let plane = reg_sensor_angle_plane(slot).unwrap();
            let range = reg_sensor_mag_range(slot).unwrap();
            let dis = reg_motor_disable_mode(slot).unwrap();
            assert!(ty < EEPROM_AREA_SIZE);
            assert!(addr < EEPROM_AREA_SIZE);
            assert!(plane < EEPROM_AREA_SIZE);
            assert!(range < EEPROM_AREA_SIZE);
            assert!(dis < EEPROM_AREA_SIZE);
        }
        assert_eq!(reg_sensor_type(4), None);
        assert_eq!(reg_sensor_bus_addr(4), None);
        assert_eq!(reg_sensor_angle_plane(4), None);
        assert_eq!(reg_sensor_mag_range(4), None);
        assert_eq!(reg_motor_disable_mode(4), None);
        assert_eq!(DISABLE_MODE_COAST, 0);
        assert_eq!(DISABLE_MODE_BRAKE, 1);
    }

    #[test]
    fn scan_sensor_registers_and_freq_encoding() {
        assert!(REG_CMD_SCAN_SENSORS < EEPROM_AREA_SIZE);
        assert!(REG_SCAN_SENSOR_COUNT >= EEPROM_AREA_SIZE && REG_SCAN_SENSOR_COUNT < CONTROL_TABLE_SIZE);
        for slot in 0..SCAN_SENSOR_SLOTS {
            let off = reg_scan_sensor(slot).unwrap();
            assert!(off >= EEPROM_AREA_SIZE);
            assert!(off + SCAN_SENSOR_RECORD_SIZE <= CONTROL_TABLE_SIZE);
        }
        assert_eq!(reg_scan_sensor(SCAN_SENSOR_SLOTS), None);

        for freq in [0, 50_000, 100_000, 400_000, 1_000_000, 2_000_000, 6_300_000] {
            let code = encode_scan_freq_hz(freq);
            assert_eq!(decode_scan_freq_hz(code), freq);
        }
        // 6-bit frequency code (`SCAN_FREQ_CODE_MASK = 0x3F`) saturates at 6.3 MHz.
        assert_eq!(decode_scan_freq_hz(encode_scan_freq_hz(8_000_000)), 6_300_000);
    }

    #[test]
    fn apply_config_registers_occupy_reserved_space_only() {
        // No renumbering: generation sits in the reserved 0x1FC tail, the
        // apply trigger on the formerly reserved 0xE0 byte, and neither
        // overlaps any pre-existing named register.
        assert_eq!(REG_CONFIG_GENERATION, 0x1FC);
        assert_eq!(REG_CONFIG_GENERATION + CONFIG_GENERATION_LEN, CONTROL_TABLE_SIZE);
        assert_eq!(REG_CMD_APPLY_CONFIG, 0xE0);
        assert_eq!(CMD_APPLY_CONFIG, 0x01);
        assert!(REG_CONFIG_GENERATION > REG_HARDWARE_CAPABILITIES + 4 - 1);
        assert_eq!(bus::REG_CONFIG_GENERATION, REG_CONFIG_GENERATION as u16);
        assert_eq!(bus::REG_CMD_APPLY_CONFIG, REG_CMD_APPLY_CONFIG as u16);
        assert_eq!(offsets::REG_CONFIG_GENERATION, REG_CONFIG_GENERATION);
        assert_eq!(offsets::REG_CMD_APPLY_CONFIG, REG_CMD_APPLY_CONFIG);
    }

    #[test]
    fn burst_blocks_are_valid_and_profile_blocks_cover_profile_registers() {
        for block in [
            BURST_BLOCK_SYSTEM,
            BURST_BLOCK_SENSOR_BUS,
            BURST_BLOCK_MOTOR_BANK,
            BURST_BLOCK_LIMITS_GAINS,
            BURST_BLOCK_COMMAND,
            BURST_BLOCK_TELEMETRY,
            BURST_BLOCK_CONFIG_GENERATION,
            BURST_BLOCK_HIL_TELEMETRY,
        ] {
            assert!(block.is_valid(), "{} must lie inside the table", block.name);
        }
        // Exact spans against the pre-existing map (no renumbering).
        assert_eq!((BURST_BLOCK_SYSTEM.offset, BURST_BLOCK_SYSTEM.len), (0x00, 0x20));
        assert_eq!((BURST_BLOCK_SENSOR_BUS.offset, BURST_BLOCK_SENSOR_BUS.len), (0x20, 0x40));
        assert_eq!((BURST_BLOCK_MOTOR_BANK.offset, BURST_BLOCK_MOTOR_BANK.len), (0x60, 0x80));
        assert_eq!(
            (BURST_BLOCK_LIMITS_GAINS.offset, BURST_BLOCK_LIMITS_GAINS.len),
            (0xE3, 0x3D)
        );
        assert_eq!((BURST_BLOCK_COMMAND.offset, BURST_BLOCK_COMMAND.len), (0x12C, 16));
        assert_eq!(
            (BURST_BLOCK_TELEMETRY.offset, BURST_BLOCK_TELEMETRY.len),
            (0x140, 0x2A)
        );

        // Per-motor sub-blocks tile the bank exactly.
        for slot in 0..4 {
            let block = burst_block_motor(slot).unwrap();
            assert_eq!(block.offset, (MOTOR_BANK_START + slot * MOTOR_SLOT_SIZE) as u16);
            assert_eq!(block.len, MOTOR_SLOT_SIZE as u16);
        }
        assert_eq!(burst_block_motor(4), None);

        // Every register bareConfig INI restore writes is covered by one
        // of the three profile blocks.
        let profile_regs: &[usize] = &[
            REG_JOINT0_ADDR, REG_JOINT1_ADDR, REG_JOINT2_ADDR, REG_JOINT3_ADDR,
            REG_CALIBRATION_VOLTAGE, REG_CALIBRATION_VALID, REG_KP_VELOCITY,
            REG_SENSOR0_BUS_ADDR, REG_SENSOR1_BUS_ADDR, REG_SENSOR2_BUS_ADDR,
            REG_SENSOR3_BUS_ADDR, REG_SENSOR_READ_MODE, REG_SENSOR_GAIN_CHANNEL,
            REG_SENSOR_GAIN, REG_SENSOR_OFFSET_1, REG_SENSOR_OFFSET_2,
            REG_SENSOR_BUS_FREQ_HZ, REG_SENSOR_RANGE, REG_SENSOR_AVERAGING,
            REG_SENSOR_CRC_ENABLE, REG_SENSOR_TEMPCO, REG_PWM_FREQUENCY_HZ,
            REG_MOTOR0_POLE_PAIRS, REG_SENSOR0_TYPE, REG_SENSOR1_TYPE,
            REG_SENSOR2_TYPE, REG_SENSOR3_TYPE,
            REG_COUPLING_MASK, REG_HOMING_OFFSET, REG_CURRENT_LIMIT,
            REG_VELOCITY_LIMIT, REG_MIN_POSITION_LIMIT, REG_MAX_POSITION_LIMIT,
            REG_VOLTAGE_LIMIT, REG_POS_P_GAIN, REG_POS_I_GAIN, REG_POS_D_GAIN,
            REG_VEL_P_GAIN, REG_VEL_I_GAIN,
        ];
        for reg in profile_regs {
            assert!(
                RUNTIME_PROFILE_BURST_BLOCKS
                    .iter()
                    .any(|b| b.contains(*reg as u16)),
                "register 0x{reg:03X} not covered by a profile burst block"
            );
        }
        // Motor-bank calibration fields (zero angle @+0x0E, direction @+0x12).
        for slot in 0..4 {
            let base = (MOTOR_BANK_START + slot * MOTOR_SLOT_SIZE) as u16;
            assert!(BURST_BLOCK_MOTOR_BANK.contains(base + 0x0E));
            assert!(BURST_BLOCK_MOTOR_BANK.contains(base + 0x12));
        }
        assert_eq!(RUNTIME_PROFILE_BURST_BLOCKS.len(), 3);
        assert_eq!(
            BURST_BLOCK_SENSOR_BUS.relative_offset(REG_PWM_FREQUENCY_HZ as u16),
            Some((REG_PWM_FREQUENCY_HZ - BURST_BLOCK_SENSOR_BUS.offset as usize) as u16)
        );
        assert_eq!(BURST_BLOCK_SENSOR_BUS.relative_offset(0x60), None);
    }

    #[test]
    fn motor_type_registers_occupy_reserved_bytes_only() {
        // No renumbering: Motor{i}Type bytes were previously reserved
        // (command-block padding 0x12E..0x12F, RAM tail 0x1D5..0x1D7).
        assert_eq!(REG_MOTOR0_TYPE, 0x12E);
        assert_eq!(REG_MOTOR1_TYPE, 0x12F);
        assert_eq!(REG_MOTOR2_TYPE, 0x1D5);
        assert_eq!(REG_MOTOR3_TYPE, 0x1D6);
        for slot in 0..4 {
            let off = reg_motor_type(slot).unwrap();
            assert!(off < CONTROL_TABLE_SIZE);
            // Must not collide with neighbouring named registers.
            assert_ne!(off, REG_TORQUE_ENABLE);
            assert_ne!(off, REG_OPERATING_MODE);
            assert_ne!(off, REG_CPU_LOAD_PCT);
            assert_ne!(off, REG_HARDWARE_ERROR_STATUS_EXT);
            assert_eq!(bus::REG_MOTOR0_TYPE, REG_MOTOR0_TYPE as u16);
            assert_eq!(offsets::REG_MOTOR3_TYPE, REG_MOTOR3_TYPE);
        }
        assert_eq!(reg_motor_type(4), None);
        // 0x1D7 stays reserved (next named register is at 0x1D8).
        assert!(REG_MOTOR3_TYPE < REG_HARDWARE_ERROR_STATUS_EXT);
        assert_eq!(REG_HARDWARE_ERROR_STATUS_EXT, 0x1D8);
    }

    #[test]
    fn motor_type_enum_masks_and_claims() {
        assert_eq!(MotorType::None as u8, MOTOR_TYPE_NONE);
        assert_eq!(MotorType::Bldc as u8, 1);
        assert_eq!(MotorType::Dc as u8, 2);
        assert_eq!(MotorType::Stepper as u8, 3);
        assert_eq!(MotorType::None.half_bridge_claim(), 0);
        assert_eq!(MotorType::Bldc.half_bridge_claim(), 3);
        assert_eq!(MotorType::Dc.half_bridge_claim(), 2);
        assert_eq!(MotorType::Stepper.half_bridge_claim(), 4);
        for ty in MotorType::ALL {
            assert_eq!(MotorType::try_from(*ty as u8), Ok(*ty));
            assert_eq!(MotorType::from_str_name(ty.as_str()), Some(*ty));
        }
        assert_eq!(MotorType::from_str_name("BLDC"), Some(MotorType::Bldc));
        assert_eq!(MotorType::from_str_name("DC"), Some(MotorType::Dc));
        assert_eq!(MotorType::try_from(4), Err(4));

        // Driver mask encode/decode mirrors the sensor-mask wire format.
        let locked = encode_driver_capable_motor_mask(
            MotorType::Bldc.bit() | MotorType::Dc.bit(),
            false,
        );
        assert_eq!(locked & MOTOR_MASK_LOCKED_BIT, MOTOR_MASK_LOCKED_BIT);
        assert_eq!(
            decode_driver_capable_motor_mask(locked),
            (MotorType::Bldc.bit() | MotorType::Dc.bit(), false)
        );
        let open = encode_driver_capable_motor_mask(MotorType::Stepper.bit(), true);
        assert_eq!(open & MOTOR_MASK_LOCKED_BIT, 0);
        assert_eq!(
            decode_driver_capable_motor_mask(open),
            (MotorType::Stepper.bit(), true)
        );

        for slot in 0..4 {
            assert!(reg_driver_capable_motor_mask(slot).unwrap() >= CONTROL_TABLE_SIZE);
            assert!(reg_driver_half_bridge_count(slot).unwrap() >= CONTROL_TABLE_SIZE);
        }
        assert_eq!(reg_driver_capable_motor_mask(4), None);
        assert_eq!(reg_driver_half_bridge_count(4), None);
        // Extended driver space must not collide with sensor masks/map.
        assert!(REG_DRIVER0_CAPABLE_MOTOR_MASK > REG_SENSOR_MAP + 4);
        assert!(REG_DRIVER0_HALF_BRIDGE_COUNT > REG_DRIVER3_CAPABLE_MOTOR_MASK + 2);
    }

    #[test]
    fn adrc_registers_occupy_free_extended_space_only() {
        // No renumbering: the ADRC block starts right after the driver
        // half-bridge counts (0x260..0x263) and its byte ranges are
        // pairwise disjoint from every previously allocated extended
        // register (sensor masks 0x230.., sensor map 0x248, driver
        // masks 0x250.., half-bridge counts 0x260..).
        assert_eq!(REG_OUTER_CONTROLLER0_MODE, 0x264);
        assert_eq!(REG_ADRC_JOINT0_BASE, 0x268);
        assert_eq!(CONTROL_TABLE_ADRC_END, 0x2A8);
        // Extended size grew past the ADRC/HIL/aux blocks to house relocated
        // non-overlapping registers (0x304..0x340); ADRC offsets unchanged.
        assert_eq!(CONTROL_TABLE_EXTENDED_SIZE, 0x340);
        assert!(REG_OUTER_CONTROLLER0_MODE > REG_DRIVER3_HALF_BRIDGE_COUNT);

        // (start, exclusive_end) of every extended allocation.
        let prior: [(usize, usize); 10] = [
            (REG_SENSOR0_SUPPORTED_MASK, REG_SENSOR0_SUPPORTED_MASK + 2),
            (REG_SENSOR1_SUPPORTED_MASK, REG_SENSOR1_SUPPORTED_MASK + 2),
            (REG_SENSOR2_SUPPORTED_MASK, REG_SENSOR2_SUPPORTED_MASK + 2),
            (REG_SENSOR3_SUPPORTED_MASK, REG_SENSOR3_SUPPORTED_MASK + 2),
            (REG_SENSOR_MAP, REG_SENSOR_MAP + 4),
            (REG_DRIVER0_CAPABLE_MOTOR_MASK, REG_DRIVER0_CAPABLE_MOTOR_MASK + 2),
            (REG_DRIVER1_CAPABLE_MOTOR_MASK, REG_DRIVER1_CAPABLE_MOTOR_MASK + 2),
            (REG_DRIVER2_CAPABLE_MOTOR_MASK, REG_DRIVER2_CAPABLE_MOTOR_MASK + 2),
            (REG_DRIVER3_CAPABLE_MOTOR_MASK, REG_DRIVER3_CAPABLE_MOTOR_MASK + 2),
            (REG_DRIVER0_HALF_BRIDGE_COUNT, REG_DRIVER3_HALF_BRIDGE_COUNT + 1),
        ];
        let disjoint = |a: (usize, usize), b: (usize, usize)| a.1 <= b.0 || b.1 <= a.0;

        let mut adrc: [(usize, usize); 20] = [(0, 0); 20];
        let mut n = 0;
        for slot in 0..4 {
            let mode = reg_outer_controller_mode(slot).unwrap();
            adrc[n] = (mode, mode + 1);
            n += 1;
            for off in [
                reg_adrc_omega_c(slot).unwrap(),
                reg_adrc_omega_o(slot).unwrap(),
                reg_adrc_b0(slot).unwrap(),
                reg_adrc_limit(slot).unwrap(),
            ] {
                adrc[n] = (off, off + 4);
                n += 1;
            }
        }
        assert_eq!(n, 20);
        for (i, &a) in adrc.iter().enumerate() {
            assert!(a.0 >= CONTROL_TABLE_SIZE, "ADRC reg {a:?} inside the 512B table");
            assert!(a.1 <= CONTROL_TABLE_EXTENDED_SIZE);
            for &p in &prior {
                assert!(disjoint(a, p), "ADRC range {a:?} overlaps prior extended {p:?}");
            }
            for &b in adrc.iter().skip(i + 1) {
                assert!(disjoint(a, b), "ADRC ranges {a:?} and {b:?} overlap");
            }
        }
        // Slot helpers tile the block exactly and reject slot 4.
        assert_eq!(reg_outer_controller_mode(3), Some(0x267));
        assert_eq!(reg_adrc_joint_base(3), Some(0x298));
        assert_eq!(reg_adrc_limit(3).unwrap() + 4, CONTROL_TABLE_ADRC_END);
        assert_eq!(reg_outer_controller_mode(4), None);
        assert_eq!(reg_adrc_omega_c(4), None);
        assert_eq!(reg_adrc_omega_o(4), None);
        assert_eq!(reg_adrc_b0(4), None);
        assert_eq!(reg_adrc_limit(4), None);
        // Named aliases and bus/offsets mirrors agree.
        assert_eq!(REG_JOINT3_ADRC_LIMIT + 4, CONTROL_TABLE_ADRC_END);
        assert_eq!(bus::REG_JOINT0_ADRC_OMEGA_C, REG_JOINT0_ADRC_OMEGA_C as u16);
        assert_eq!(offsets::REG_OUTER_CONTROLLER2_MODE, REG_OUTER_CONTROLLER2_MODE);
    }

    #[test]
    fn hil_telemetry_registers_occupy_free_extended_space_only() {
        // No renumbering: the HIL block starts exactly at the end of the
        // ADRC block (0x2A8) and every previously allocated register —
        // in-table and extended — is pairwise disjoint from it.
        assert_eq!(REG_SAMPLE_TIMESTAMP_US, 0x2A8);
        assert_eq!(REG_SAMPLE_LOOP_TIME_US, 0x2AC);
        assert_eq!(REG_RAW_SENSOR_ANGLE, 0x2B0);
        assert_eq!(REG_PHASE_CURRENT_A, 0x2B4);
        assert_eq!(REG_PHASE_CURRENT_B, 0x2B8);
        assert_eq!(REG_PHASE_CURRENT_C, 0x2BC);
        assert_eq!(REG_HIL_TELEMETRY_END, 0x2C0);
        assert_eq!(HIL_TELEMETRY_LEN, 0x18);
        assert!(CONTROL_TABLE_EXTENDED_SIZE >= REG_HIL_TELEMETRY_END);
        assert_eq!(REG_HIL_TELEMETRY_BASE, CONTROL_TABLE_ADRC_END);
        // ADRC joint-3 limit ends where the HIL block begins.
        assert_eq!(reg_adrc_limit(3).unwrap() + 4, REG_SAMPLE_TIMESTAMP_US);

        let hil: [(usize, usize); 6] = [
            (REG_SAMPLE_TIMESTAMP_US, REG_SAMPLE_TIMESTAMP_US + 4),
            (REG_SAMPLE_LOOP_TIME_US, REG_SAMPLE_LOOP_TIME_US + 2),
            (REG_RAW_SENSOR_ANGLE, REG_RAW_SENSOR_ANGLE + 4),
            (REG_PHASE_CURRENT_A, REG_PHASE_CURRENT_A + 4),
            (REG_PHASE_CURRENT_B, REG_PHASE_CURRENT_B + 4),
            (REG_PHASE_CURRENT_C, REG_PHASE_CURRENT_C + 4),
        ];
        let disjoint = |a: (usize, usize), b: (usize, usize)| a.1 <= b.0 || b.1 <= a.0;

        // Every extended allocation that predates this block.
        let prior_extended: [(usize, usize); 11] = [
            (REG_SENSOR0_SUPPORTED_MASK, REG_SENSOR0_SUPPORTED_MASK + 2),
            (REG_SENSOR1_SUPPORTED_MASK, REG_SENSOR1_SUPPORTED_MASK + 2),
            (REG_SENSOR2_SUPPORTED_MASK, REG_SENSOR2_SUPPORTED_MASK + 2),
            (REG_SENSOR3_SUPPORTED_MASK, REG_SENSOR3_SUPPORTED_MASK + 2),
            (REG_SENSOR_MAP, REG_SENSOR_MAP + 4),
            (REG_DRIVER0_CAPABLE_MOTOR_MASK, REG_DRIVER0_CAPABLE_MOTOR_MASK + 2),
            (REG_DRIVER1_CAPABLE_MOTOR_MASK, REG_DRIVER1_CAPABLE_MOTOR_MASK + 2),
            (REG_DRIVER2_CAPABLE_MOTOR_MASK, REG_DRIVER2_CAPABLE_MOTOR_MASK + 2),
            (REG_DRIVER3_CAPABLE_MOTOR_MASK, REG_DRIVER3_CAPABLE_MOTOR_MASK + 2),
            (REG_DRIVER0_HALF_BRIDGE_COUNT, REG_DRIVER3_HALF_BRIDGE_COUNT + 1),
            (REG_ADRC_JOINT0_BASE, CONTROL_TABLE_ADRC_END),
        ];
        for (i, &a) in hil.iter().enumerate() {
            assert!(a.0 >= CONTROL_TABLE_SIZE, "HIL reg {a:?} inside the 512B table");
            assert!(a.1 <= CONTROL_TABLE_EXTENDED_SIZE);
            for &p in &prior_extended {
                assert!(disjoint(a, p), "HIL range {a:?} overlaps prior extended {p:?}");
            }
            for &b in hil.iter().skip(i + 1) {
                assert!(disjoint(a, b), "HIL ranges {a:?} and {b:?} overlap");
            }
            // No in-table register address collides (spot-check the
            // neighbourhood the legacy loop-time register lives in).
            assert_ne!(a.0, REG_LOOP_TIME_US);
            assert_ne!(a.0, REG_CONFIG_GENERATION);
            assert_ne!(a.0, REG_HARDWARE_CAPABILITIES);
        }
        // The 2-byte padding at 0x2AE..0x2B0 stays reserved inside the block.
        assert_eq!(REG_SAMPLE_LOOP_TIME_US + 2 + 2, REG_RAW_SENSOR_ANGLE);

        // Burst coverage: one block spans the whole telemetry group and
        // nothing before it.
        assert_eq!((BURST_BLOCK_HIL_TELEMETRY.offset, BURST_BLOCK_HIL_TELEMETRY.len), (0x2A8, 0x18));
        assert!(BURST_BLOCK_HIL_TELEMETRY.is_valid());
        assert!(!BURST_BLOCK_HIL_TELEMETRY.is_in_table());
        assert!(BURST_BLOCK_HIL_TELEMETRY.contains(REG_SAMPLE_TIMESTAMP_US as u16));
        assert!(BURST_BLOCK_HIL_TELEMETRY.contains(REG_PHASE_CURRENT_C as u16));
        assert!(!BURST_BLOCK_HIL_TELEMETRY.contains(REG_ADRC_JOINT0_BASE as u16));
        assert_eq!(
            BURST_BLOCK_HIL_TELEMETRY.relative_offset(REG_RAW_SENSOR_ANGLE as u16),
            Some(0x08)
        );

        // bus/offsets mirrors agree.
        assert_eq!(bus::REG_SAMPLE_TIMESTAMP_US, REG_SAMPLE_TIMESTAMP_US as u16);
        assert_eq!(bus::REG_PHASE_CURRENT_C, REG_PHASE_CURRENT_C as u16);
        assert_eq!(offsets::REG_RAW_SENSOR_ANGLE, REG_RAW_SENSOR_ANGLE);
        assert_eq!(offsets::REG_SAMPLE_LOOP_TIME_US, REG_SAMPLE_LOOP_TIME_US);
    }

    #[test]
    fn outer_controller_mode_enum_and_adrc_validity_window() {
        assert_eq!(OuterControllerMode::Pid as u8, OUTER_CONTROLLER_PID);
        assert_eq!(OuterControllerMode::Adrc as u8, OUTER_CONTROLLER_ADRC);
        assert_eq!(OuterControllerMode::default(), OuterControllerMode::Pid);
        for mode in OuterControllerMode::ALL {
            assert_eq!(OuterControllerMode::try_from(*mode as u8), Ok(*mode));
            assert_eq!(OuterControllerMode::from_str_name(mode.as_str()), Some(*mode));
        }
        assert_eq!(OuterControllerMode::from_str_name("ADRC"), Some(OuterControllerMode::Adrc));
        assert_eq!(OuterControllerMode::try_from(2), Err(2));

        assert!(adrc_params_valid(
            DEFAULT_ADRC_OMEGA_C,
            DEFAULT_ADRC_OMEGA_O,
            DEFAULT_ADRC_B0,
            DEFAULT_ADRC_LIMIT
        ));
        assert!(adrc_params_valid(15.0, 60.0, 1.0, 0.0), "limit 0 = unlimited");
        assert!(!adrc_params_valid(0.0, 60.0, 1.0, 0.0));
        assert!(!adrc_params_valid(-15.0, 60.0, 1.0, 0.0));
        assert!(!adrc_params_valid(15.0, 0.0, 1.0, 0.0));
        assert!(!adrc_params_valid(15.0, 60.0, 0.0, 0.0));
        assert!(!adrc_params_valid(15.0, 60.0, -1.0, 0.0));
        assert!(!adrc_params_valid(f32::NAN, 60.0, 1.0, 0.0));
        assert!(!adrc_params_valid(15.0, f32::INFINITY, 1.0, 0.0));
        assert!(!adrc_params_valid(15.0, 60.0, 1.0, -0.5));
        assert!(!adrc_params_valid(ADRC_OMEGA_C_MAX + 1.0, 60.0, 1.0, 0.0));
        assert!(!adrc_params_valid(15.0, ADRC_OMEGA_O_MAX + 1.0, 1.0, 0.0));
        assert!(!adrc_params_valid(15.0, 60.0, ADRC_B0_MAX + 1.0, 0.0));
        assert!(adrc_params_valid(ADRC_OMEGA_C_MAX, ADRC_OMEGA_O_MAX, ADRC_B0_MAX, 0.0));
    }
}
