//! DaisyUI mockup-phone composition. See the live docs for complete examples.

styled_component!(MockupPhone, MockupPhoneProps, mockup_phone, div, "mockup-phone", MockupPhoneVariant {
    Default => "",
});

styled_component!(MockupPhoneCamera, MockupPhoneCameraProps, mockup_phone_camera, div, "mockup-phone-camera", MockupPhoneCameraVariant {
    Default => "",
});

styled_component!(MockupPhoneDisplay, MockupPhoneDisplayProps, mockup_phone_display, div, "mockup-phone-display", MockupPhoneDisplayVariant {
    Default => "",
});
