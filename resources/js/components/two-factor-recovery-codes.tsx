import { Form } from '@inertiajs/react';
import { Eye, EyeOff, LockKeyhole, RefreshCw } from 'lucide-react';
import { useRef, useState } from 'react';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { regenerateRecoveryCodes } from '@/routes/two-factor';

type Props = {
    recoveryCodes: string[];
};

export default function TwoFactorRecoveryCodes({ recoveryCodes }: Props) {
    const [codesAreVisible, setCodesAreVisible] = useState<boolean>(false);
    const codesSectionRef = useRef<HTMLDivElement | null>(null);

    const toggleCodesVisibility = () => {
        setCodesAreVisible(!codesAreVisible);

        if (!codesAreVisible) {
            setTimeout(() => {
                codesSectionRef.current?.scrollIntoView({
                    behavior: 'smooth',
                    block: 'nearest',
                });
            });
        }
    };

    const RecoveryCodeIconComponent = codesAreVisible ? EyeOff : Eye;

    return (
        <Card>
            <CardHeader>
                <CardTitle className="flex gap-3">
                    <LockKeyhole className="size-4" aria-hidden="true" />
                    2FA recovery codes
                </CardTitle>
                <CardDescription>
                    Recovery codes let you regain access if you lose your 2FA device. Store them in a secure password
                    manager.
                </CardDescription>
            </CardHeader>
            <CardContent>
                <div className="flex flex-col gap-3 select-none sm:flex-row sm:items-center sm:justify-between">
                    <Button
                        onClick={toggleCodesVisibility}
                        className="w-fit"
                        aria-expanded={codesAreVisible}
                        aria-controls="recovery-codes-section"
                    >
                        <RecoveryCodeIconComponent className="size-4" aria-hidden="true" />
                        {codesAreVisible ? 'Hide' : 'View'} recovery codes
                    </Button>

                    {codesAreVisible && (
                        <Form {...regenerateRecoveryCodes.form()} options={{ preserveScroll: true }}>
                            {({ processing }) => (
                                <Button
                                    variant="secondary"
                                    type="submit"
                                    disabled={processing}
                                    aria-describedby="regenerate-warning"
                                >
                                    <RefreshCw /> Regenerate codes
                                </Button>
                            )}
                        </Form>
                    )}
                </div>
                <div
                    id="recovery-codes-section"
                    className={`relative overflow-hidden transition-all duration-300 ${codesAreVisible ? 'h-auto opacity-100' : 'h-0 opacity-0'}`}
                    aria-hidden={!codesAreVisible}
                >
                    <div className="mt-3 space-y-3">
                        <div
                            ref={codesSectionRef}
                            className="grid gap-1 rounded-lg bg-muted p-4 font-mono text-sm"
                            role="list"
                            aria-label="Recovery codes"
                        >
                            {recoveryCodes.length ? (
                                recoveryCodes.map((code) => (
                                    <div key={code} role="listitem" className="select-text">
                                        {code}
                                    </div>
                                ))
                            ) : (
                                <p className="font-sans text-muted-foreground">
                                    You have used all of your recovery codes.
                                </p>
                            )}
                        </div>

                        <div className="text-xs text-muted-foreground select-none">
                            <p id="regenerate-warning">
                                Each recovery code can be used once to access your account and will be removed after
                                use. If you need more, click <span className="font-bold">Regenerate codes</span> above.
                            </p>
                        </div>
                    </div>
                </div>
            </CardContent>
        </Card>
    );
}
