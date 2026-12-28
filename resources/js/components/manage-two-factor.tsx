import { Form } from '@inertiajs/react';
import { ShieldCheck } from 'lucide-react';
import { useState } from 'react';
import Heading from '@/components/heading';
import TwoFactorRecoveryCodes from '@/components/two-factor-recovery-codes';
import TwoFactorSetupModal from '@/components/two-factor-setup-modal';
import { Button } from '@/components/ui/button';
import { disable, enable } from '@/routes/two-factor';
import type { TwoFactorSetup } from '@/types';

type Props = {
    setup: TwoFactorSetup | null;
    recoveryCodes: string[] | null;
};

export default function ManageTwoFactor({ setup, recoveryCodes }: Props) {
    const [showSetupModal, setShowSetupModal] = useState<boolean>(false);

    return (
        <div className="space-y-6">
            <Heading
                variant="small"
                title="Two-factor authentication"
                description="Manage your two-factor authentication settings"
            />
            {recoveryCodes ? (
                <div className="flex flex-col items-start justify-start space-y-4">
                    <p className="text-sm text-muted-foreground">
                        You will be prompted for a secure, random pin during login, which you can retrieve from the
                        TOTP-supported application on your phone.
                    </p>

                    <div className="relative inline">
                        <Form {...disable.form()}>
                            {({ processing }) => (
                                <Button variant="destructive" type="submit" disabled={processing}>
                                    Disable 2FA
                                </Button>
                            )}
                        </Form>
                    </div>

                    <TwoFactorRecoveryCodes recoveryCodes={recoveryCodes} />
                </div>
            ) : (
                <div className="flex flex-col items-start justify-start space-y-4">
                    <p className="text-sm text-muted-foreground">
                        When you enable two-factor authentication, you will be prompted for a secure pin during login.
                        This pin can be retrieved from a TOTP-supported application on your phone.
                    </p>

                    <div>
                        {setup ? (
                            <Button onClick={() => setShowSetupModal(true)}>
                                <ShieldCheck />
                                Continue setup
                            </Button>
                        ) : (
                            <Form {...enable.form()} onSuccess={() => setShowSetupModal(true)}>
                                {({ processing }) => (
                                    <Button type="submit" disabled={processing}>
                                        Enable 2FA
                                    </Button>
                                )}
                            </Form>
                        )}
                    </div>
                </div>
            )}

            {setup && (
                <TwoFactorSetupModal setup={setup} isOpen={showSetupModal} onClose={() => setShowSetupModal(false)} />
            )}
        </div>
    );
}
