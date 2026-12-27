//! The first patches of a new bank. The original has only its default patch, 128 times. These were made for the WebCLAP.

use crate::parameters::{
    glide_active::*, glide_bpm_sync::*, glide_time::*, lfo_shape::LfoShape,
    operator_wave_type::WaveType, velocity_sensitivity::VelocitySensitivityValue, voice_mode::*, *,
};
use crate::sync::PatchBank;

use LfoParameter as L;
use MasterParameter as M;
use OperatorParameter as O;

/// Parameters that differ from the default patch
#[derive(Default)]
struct Sound(Vec<(Parameter, f32)>);

impl Sound {
    fn set(mut self, parameter: Parameter, value: impl ParameterValue) -> Self {
        self.0.push((parameter, value.to_patch()));
        self
    }

    fn volume(self, volume: f32) -> Self {
        self.set(
            Parameter::Master(M::Volume),
            MasterVolumeValue::new_from_audio(volume),
        )
    }

    /// One voice that slides from key to key
    fn lead(self, seconds: f32) -> Self {
        self.set(
            Parameter::Master(M::VoiceMode),
            VoiceModeValue::new_from_audio(VoiceMode::Monophonic),
        )
        .set(
            Parameter::Master(M::GlideActive),
            GlideActiveValue::new_from_audio(GlideActive::Legato),
        )
        .set(
            Parameter::Master(M::GlideBpmSync),
            GlideBpmSyncValue::new_from_audio(false),
        )
        .set(
            Parameter::Master(M::GlideTime),
            GlideTimeValue::new_from_audio(seconds),
        )
    }

    /// Operator 1 to 4 with its frequency ratio, and attack, decay, sustain and release
    fn op(self, number: u8, ratio: &str, envelope: [f64; 4]) -> Op {
        let ratio = OperatorFrequencyRatioValue::new_from_text(ratio).unwrap_or_default();
        let [attack, decay, sustain, release] = envelope;

        Op(self, number - 1)
            .set(O::FrequencyRatio, ratio)
            .set(
                O::AttackDuration,
                OperatorAttackDurationValue::new_from_audio(attack),
            )
            .set(
                O::DecayDuration,
                OperatorDecayDurationValue::new_from_audio(decay),
            )
            .set(
                O::SustainVolume,
                OperatorSustainVolumeValue::new_from_audio(sustain as f32),
            )
            .set(
                O::ReleaseDuration,
                OperatorReleaseDurationValue::new_from_audio(release),
            )
    }

    /// LFO 1 to 4 with a free frequency in Hz
    fn lfo(self, number: u8, target: Parameter, shape: LfoShape, hz: f64, amount: f32) -> Self {
        let target = LfoTargetParameter::new(target);
        let lfo = |parameter| Parameter::Lfo(number - 1, parameter);

        match number {
            1 => self.set(lfo(L::Target), Lfo1TargetParameterValue(target)),
            2 => self.set(lfo(L::Target), Lfo2TargetParameterValue(target)),
            3 => self.set(lfo(L::Target), Lfo3TargetParameterValue(target)),
            _ => self.set(lfo(L::Target), Lfo4TargetParameterValue(target)),
        }
        .set(lfo(L::BpmSync), LfoBpmSyncValue(false))
        .set(lfo(L::Shape), LfoShapeValue(shape))
        .set(lfo(L::FrequencyFree), LfoFrequencyFreeValue(hz))
        .set(lfo(L::Amount), LfoAmountValue(amount))
    }

    fn vibrato(self, hz: f64, amount: f32) -> Self {
        self.lfo(
            1,
            Parameter::Master(M::Frequency),
            LfoShape::Sine,
            hz,
            amount,
        )
    }
}

struct Op(Sound, u8);

impl Op {
    fn set(self, parameter: OperatorParameter, value: impl ParameterValue) -> Self {
        Self(
            self.0.set(Parameter::Operator(self.1, parameter), value),
            self.1,
        )
    }

    /// How loud it is itself
    fn mix(self, level: f32) -> Self {
        self.set(O::MixOut, OperatorMixOutValue::new_from_audio(level))
    }

    /// How much it modulates others, all of them with a lower number
    fn mods(self, targets: &[usize], index: f32) -> Self {
        let targets: Vec<_> = (1..=self.1 as usize)
            .map(|n| targets.contains(&n))
            .collect();
        let targets = ModTargetStorage::new(&targets);

        match self.1 {
            1 => self.set(
                O::ModTargets,
                Operator2ModulationTargetValue::new_from_audio(targets),
            ),
            2 => self.set(
                O::ModTargets,
                Operator3ModulationTargetValue::new_from_audio(targets),
            ),
            _ => self.set(
                O::ModTargets,
                Operator4ModulationTargetValue::new_from_audio(targets),
            ),
        }
        .set(O::ModOut, OperatorModOutValue::new_from_audio(index))
    }

    /// Harder keys, brighter sound
    fn touch(self, sensitivity: f32) -> Self {
        self.set(
            O::VelocitySensitivityModOut,
            VelocitySensitivityValue::new_from_audio(sensitivity),
        )
    }

    fn feedback(self, index: f32) -> Self {
        self.set(O::Feedback, OperatorFeedbackValue::new_from_audio(index))
    }

    fn wave(self, wave: WaveType) -> Self {
        self.set(O::WaveType, OperatorWaveTypeValue::new_from_audio(wave))
    }

    fn fine(self, factor: f64) -> Self {
        self.set(
            O::FrequencyFine,
            OperatorFrequencyFineValue::new_from_audio(factor),
        )
    }

    fn free(self, factor: f64) -> Self {
        self.set(
            O::FrequencyFree,
            OperatorFrequencyFreeValue::new_from_audio(factor),
        )
    }

    /// 0 left, 1 right
    fn pan(self, position: f32) -> Self {
        self.set(O::Panning, OperatorPanningValue::new_from_audio(position))
    }

    fn op(self, number: u8, ratio: &str, envelope: [f64; 4]) -> Op {
        self.0.op(number, ratio, envelope)
    }

    fn end(self) -> Sound {
        self.0
    }
}

fn sound() -> Sound {
    Sound::default()
}

#[rustfmt::skip]
fn sounds() -> Vec<(&'static str, Sound)> {
    use LfoShape::*;
    let op = Parameter::Operator;

    vec![
        ("Electric Piano", sound()
            .op(1, "1", [0.0, 3.0, 0.0, 0.3]).mix(0.9)
            .op(2, "2", [0.0, 0.35, 0.0, 0.15]).free(7.0).mods(&[1], 0.7).touch(0.8)
            .op(3, "1", [0.0, 3.5, 0.0, 0.3]).fine(1.002).mix(0.8)
            .op(4, "1", [0.0, 1.8, 0.1, 0.3]).mods(&[3], 1.3).touch(0.7).end()
            .lfo(1, op(0, O::Panning), Sine, 4.5, 0.25)
            .lfo(2, op(2, O::Panning), ReverseSine, 4.5, 0.25)),
        ("Tubular Bells", sound()
            .op(1, "1", [0.0, 4.0, 0.0, 2.5]).mix(0.8)
            .op(2, "2 sqrt(3)", [0.0, 4.0, 0.0, 2.5]).mods(&[1], 1.6).touch(0.5)
            .op(3, "1", [0.0, 3.2, 0.0, 2.5]).fine(1.004).mix(0.7)
            .op(4, "2 sqrt(3)", [0.0, 2.0, 0.0, 1.5]).fine(0.997).mods(&[3], 2.2).touch(0.5).end()),
        ("Kalimba", sound()
            .op(1, "1", [0.0, 0.9, 0.0, 0.5]).mix(1.3)
            .op(2, "5", [0.0, 0.12, 0.0, 0.1]).mods(&[1], 1.4).touch(0.7)
            .op(3, "4", [0.0, 0.2, 0.0, 0.2]).mix(0.25).end()),
        ("Vibraphone", sound()
            .op(1, "1", [0.0, 3.5, 0.0, 0.7]).mix(1.1)
            .op(2, "4", [0.0, 1.2, 0.0, 0.5]).mods(&[1], 0.6).touch(0.6)
            .op(3, "4", [0.0, 0.8, 0.0, 0.4]).mix(0.2).end()
            .lfo(1, Parameter::Master(M::Volume), Sine, 5.2, 0.5)),
        ("Music Box", sound()
            .op(1, "4", [0.0, 1.4, 0.0, 1.0]).mix(0.7).pan(0.4)
            .op(2, "4", [0.0, 0.3, 0.0, 0.3]).free(1.5).mods(&[1], 0.8).touch(0.5)
            .op(3, "8", [0.0, 0.7, 0.0, 0.6]).fine(1.003).mix(0.35).pan(0.65).end()),
        ("Clavinet", sound()
            .op(1, "1", [0.0, 1.6, 0.0, 0.08]).mix(0.9)
            .op(2, "3", [0.0, 1.0, 0.1, 0.08]).mods(&[1], 1.8).touch(0.6)
            .op(3, "1/2", [0.0, 0.9, 0.0, 0.08]).mods(&[1], 1.2).feedback(0.6).end()),
        ("Plucked String", sound()
            .op(1, "1", [0.0, 1.8, 0.0, 0.25]).mix(1.0)
            .op(2, "1", [0.0, 0.7, 0.0, 0.2]).feedback(1.1).mods(&[1], 2.0).touch(0.6)
            .op(3, "3", [0.0, 0.15, 0.0, 0.1]).mods(&[1], 1.4).touch(0.8).end()),
        ("Drawbar Organ", sound()
            .op(1, "1", [0.005, 0.1, 1.0, 0.04]).mix(0.55)
            .op(2, "2", [0.005, 0.1, 1.0, 0.04]).mix(0.4)
            .op(3, "3", [0.005, 0.1, 1.0, 0.04]).mix(0.3)
            .op(4, "1/2", [0.005, 0.1, 1.0, 0.04]).mix(0.5).end()
            .vibrato(6.2, 0.02)),
        ("Reed Organ", sound()
            .op(1, "1", [0.06, 0.2, 0.9, 0.12]).mix(0.6).pan(0.35)
            .op(2, "2", [0.06, 0.2, 0.9, 0.12]).mods(&[1], 1.5)
            .op(3, "1", [0.07, 0.2, 0.9, 0.12]).fine(1.004).mix(0.6).pan(0.65)
            .op(4, "2", [0.07, 0.2, 0.9, 0.12]).mods(&[3], 1.3).end()),
        ("Solid Bass", sound()
            .op(1, "1/2", [0.0, 1.5, 0.45, 0.1]).mix(1.3)
            .op(2, "1/2", [0.0, 0.35, 0.25, 0.1]).feedback(0.5).mods(&[1], 2.6).touch(0.6)
            .op(3, "1", [0.0, 0.08, 0.0, 0.05]).mods(&[1], 1.5).touch(0.8).end()),
        ("Rubber Bass", sound()
            .op(1, "1/2", [0.0, 1.0, 0.6, 0.12]).mix(1.3)
            .op(2, "1/2", [0.12, 0.5, 0.2, 0.15]).mods(&[1], 3.2).touch(0.5).end()
            .lead(0.07)
            .volume(1.4)),
        ("Growl Bass", sound()
            .op(1, "1/2", [0.0, 0.5, 0.9, 0.1]).mix(1.0)
            .op(2, "1", [0.01, 0.6, 0.7, 0.1]).feedback(0.7).mods(&[1], 2.2)
            .op(3, "1/2", [0.0, 0.5, 0.8, 0.1]).fine(1.006).mods(&[1], 1.2).end()
            .lfo(1, op(1, O::ModOut), Triangle, 5.0, 0.12)),
        ("Brass Section", sound()
            .op(1, "1", [0.05, 0.3, 0.85, 0.15]).mix(0.6).pan(0.35)
            .op(2, "1", [0.09, 0.5, 0.65, 0.15]).feedback(0.4).mods(&[1], 2.3).touch(0.6)
            .op(3, "1", [0.06, 0.3, 0.85, 0.15]).fine(1.005).mix(0.6).pan(0.65)
            .op(4, "1", [0.11, 0.5, 0.65, 0.15]).feedback(0.4).mods(&[3], 2.3).touch(0.6).end()),
        ("Flute", sound()
            .op(1, "1", [0.07, 0.3, 0.85, 0.12]).mix(1.1)
            .op(2, "2", [0.1, 0.3, 0.6, 0.12]).mods(&[1], 0.35)
            .op(3, "1", [0.02, 0.25, 0.15, 0.1]).wave(WaveType::WhiteNoise).mix(0.05).end()
            .vibrato(5.0, 0.025)),
        ("Hollow Reed", sound()
            .op(1, "1", [0.04, 0.2, 0.9, 0.1]).mix(1.0)
            .op(2, "2", [0.05, 0.3, 0.7, 0.1]).mods(&[1], 1.7).touch(0.4)
            .op(3, "4", [0.05, 0.3, 0.5, 0.1]).mods(&[1], 0.4).end()
            .vibrato(4.8, 0.015)),
        ("Slow Strings", sound()
            .op(1, "1", [0.5, 1.0, 0.9, 0.9]).mix(0.55).fine(0.997).pan(0.25)
            .op(2, "1", [0.6, 1.5, 0.75, 0.9]).feedback(0.9).mods(&[1], 1.5)
            .op(3, "1", [0.55, 1.0, 0.9, 1.0]).mix(0.55).fine(1.003).pan(0.75)
            .op(4, "2", [0.7, 1.5, 0.7, 1.0]).feedback(0.7).mods(&[3], 1.1).end()
            .vibrato(5.3, 0.012)),
        ("Glass Pad", sound()
            .op(1, "1", [0.9, 2.0, 0.85, 1.8]).mix(0.6).pan(0.3)
            .op(2, "3", [1.4, 2.5, 0.5, 1.8]).mods(&[1], 0.7)
            .op(3, "2", [1.2, 2.0, 0.7, 1.8]).fine(1.002).mix(0.4).pan(0.7)
            .op(4, "5", [1.8, 2.5, 0.4, 1.8]).mods(&[3], 0.5).end()
            .lfo(1, op(1, O::ModOut), Triangle, 0.3, 0.12)
            .lfo(2, op(3, O::ModOut), Triangle, 0.21, 0.12)),
        ("Night Choir", sound()
            .op(1, "1", [0.4, 1.0, 0.9, 0.9]).mix(0.6).pan(0.35)
            .op(2, "1", [0.5, 1.0, 0.7, 0.9]).free(2.99).mods(&[1], 0.5)
            .op(3, "1", [0.45, 1.0, 0.9, 1.0]).mix(0.6).fine(1.005).pan(0.65)
            .op(4, "2", [0.5, 1.0, 0.7, 1.0]).fine(0.998).mods(&[3], 0.7).end()
            .vibrato(5.6, 0.02)),
        ("Legato Lead", sound()
            .op(1, "1", [0.005, 0.4, 0.85, 0.15]).mix(0.9)
            .op(2, "1", [0.005, 0.8, 0.6, 0.15]).feedback(1.0).mods(&[1], 1.8).touch(0.5)
            .op(3, "2", [0.005, 0.5, 0.5, 0.15]).fine(1.004).mods(&[1], 0.8).end()
            .lead(0.09)
            .vibrato(5.5, 0.02)
            .volume(1.4)),
        ("Metal Sweep", sound()
            .op(1, "1", [0.3, 1.5, 0.7, 1.5]).mix(0.6).pan(0.3)
            .op(2, "sqrt(2)", [1.5, 2.5, 0.3, 1.5]).mods(&[1], 3.5)
            .op(3, "1/2", [0.4, 1.5, 0.7, 1.5]).mix(0.6).pan(0.7)
            .op(4, "sqrt(3)", [2.0, 2.0, 0.3, 1.5]).mods(&[3], 3.0).end()
            .volume(0.9)),
    ]
}

pub fn bank() -> PatchBank {
    let bank = PatchBank::default();

    for (patch, (name, sound)) in bank.patches.iter().zip(sounds()) {
        patch.set_name(name);

        for (parameter, value) in sound.0 {
            let parameter: WrappedParameter = parameter.into();

            if let Some(parameter) = patch.parameters.get(&parameter.key()) {
                parameter.set_value(value);
            }
        }
    }

    // The engine starts with values of its own and only takes what is marked as changed
    bank.set_patch_index(0);

    bank
}
