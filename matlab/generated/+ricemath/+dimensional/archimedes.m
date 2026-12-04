function varargout = archimedes(varargin)
% ARCHIMEDES Call the C archimedes function.
% Usage: out = ricemath.dimensional.archimedes(rho, drho, g, l, mu)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('archimedes', varargin{:});
end
